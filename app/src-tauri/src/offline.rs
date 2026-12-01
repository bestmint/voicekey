//! 离线识别：仅 macOS arm64（在 worker 子进程内加载安卓 ELF 引擎），其他平台禁用
use anyhow::{anyhow, bail, Result};
use base64::Engine as _;
use futures_util::StreamExt;
use md5::Md5;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Runtime};
use tokio::io::AsyncWriteExt;
use voicekey_core::{util::data_dir, Audio, Engine, Partial};

pub const SUPPORTED: bool = cfg!(all(target_os = "macos", target_arch = "aarch64"));

struct Asset {
    name: &'static str,
    url: &'static str,
    size: u64,
    sha256: Option<&'static str>,
    md5: Option<&'static str>,
}

const LIBS: &str = "https://github.com/J3n5en/voicekey/releases/download/offline-libs/";
const ASSETS: [Asset; 4] = [
    Asset { name: "libc++_shared.so", url: "libc%2B%2B_shared.so", size: 911_696, sha256: Some("e8373ee43274541efd2d34fe0588d55bf953612e1417ad47cfd2c4bd1aa383d0"), md5: None },
    Asset { name: "libiesapplogger.so", url: "libiesapplogger.so", size: 67_616, sha256: Some("08fc4396d0e80aafd83d646ed875289c5987f68a6b3f0827ba1605d2f12130f2"), md5: None },
    Asset { name: "libaudioeffect.so", url: "libaudioeffect.so", size: 7_462_456, sha256: Some("5303cab48de6ef5db6ace4d54779b0e64f9e2eb6a2600dd41638f6d9b67d110f"), md5: None },
    Asset { name: "model.flute", url: "https://lf3-effectcdn-tos.byteeffecttos.com/obj/ies.fe.effect/b78e55b937a6f7da432097d2d9dc7214?module=model", size: 185_377_526, sha256: None, md5: Some("b78e55b937a6f7da432097d2d9dc7214") },
];

impl Asset {
    fn url(&self) -> String {
        if self.url.starts_with("https://") { self.url.to_string() } else { format!("{LIBS}{}", self.url) }
    }
}

pub fn dir() -> PathBuf {
    let d = data_dir().join("offline");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn present(a: &Asset) -> bool {
    std::fs::metadata(dir().join(a.name)).is_ok_and(|m| m.len() == a.size)
}

pub fn installed() -> bool {
    SUPPORTED && ASSETS.iter().all(present)
}

// MARK: - 下载

static STATUS: Mutex<Option<Value>> = Mutex::new(None);

pub fn status() -> Value {
    if let Some(v) = STATUS.lock().unwrap().clone() {
        return v;
    }
    json!({ "state": if installed() { "ready" } else { "missing" } })
}

fn set_status<R: Runtime>(app: &AppHandle<R>, v: Value) {
    *STATUS.lock().unwrap() = Some(v.clone());
    let _ = app.emit("model", json!({ "ch": "offline", "status": v }));
}

/// 后台下载引擎库与模型，进度经 "model" 事件推送
pub fn download<R: Runtime>(app: &AppHandle<R>) {
    if !SUPPORTED || installed() || status()["state"] == "downloading" {
        return;
    }
    let app = app.clone();
    set_status(&app, json!({ "state": "downloading", "progress": 0.0 }));
    tauri::async_runtime::spawn(async move {
        let r = install(&app).await;
        set_status(&app, match r {
            Ok(()) => json!({ "state": "ready" }),
            Err(e) => json!({ "state": "failed", "error": format!("{e:#}") }),
        });
    });
}

async fn install<R: Runtime>(app: &AppHandle<R>) -> Result<()> {
    let total: u64 = ASSETS.iter().map(|a| a.size).sum();
    let mut done: u64 = ASSETS.iter().filter(|a| present(a)).map(|a| a.size).sum();
    let client = reqwest::Client::new();
    for a in ASSETS.iter().filter(|a| !present(a)) {
        let resp = client.get(a.url()).send().await?;
        if !resp.status().is_success() {
            bail!("下载失败 HTTP {}", resp.status());
        }
        let tmp = dir().join(format!("{}.part", a.name));
        let mut file = tokio::fs::File::create(&tmp).await?;
        let (mut sha, mut md5) = (Sha256::new(), Md5::new());
        let mut stream = resp.bytes_stream();
        let (mut n, mut last) = (0u64, Instant::now());
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            if a.sha256.is_some() {
                sha.update(&chunk)
            } else {
                md5.update(&chunk)
            }
            n += chunk.len() as u64;
            if last.elapsed() > Duration::from_millis(200) {
                last = Instant::now();
                set_status(app, json!({ "state": "downloading", "progress": (done + n) as f64 / total as f64 }));
            }
        }
        file.flush().await?;
        drop(file);
        let ok = match (a.sha256, a.md5) {
            (Some(h), _) => hex::encode(sha.finalize()) == h,
            (_, Some(h)) => hex::encode(md5.finalize()) == h,
            _ => true,
        };
        if !ok {
            let _ = std::fs::remove_file(&tmp);
            bail!("{} 校验失败", a.name);
        }
        std::fs::rename(&tmp, dir().join(a.name))?;
        done += a.size;
    }
    Ok(())
}

// MARK: - worker 子进程

const IDLE_TIMEOUT: Duration = Duration::from_secs(60);

/// 子进程只能处理一条识别流，整个 begin/chunk/end 会话共用同一把锁。
struct Worker {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    stdout: Option<BufReader<ChildStdout>>,
    idle_since: Option<Instant>,
}

static WORKER: Mutex<Worker> = Mutex::new(Worker { child: None, stdin: None, stdout: None, idle_since: None });
static RETAINED: AtomicBool = AtomicBool::new(false);

impl Worker {
    fn launch(&mut self) -> Result<()> {
        if !installed() {
            bail!("离线模型未下载");
        }
        let mut child = Command::new(std::env::current_exe()?)
            .arg("--offline-worker")
            .arg(dir().join("model.flute"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        self.stdin = child.stdin.take();
        self.stdout = child.stdout.take().map(BufReader::new);
        self.child = Some(child);
        Ok(())
    }

    fn running(&mut self) -> bool {
        self.child.as_mut().is_some_and(|c| c.try_wait().ok().flatten().is_none())
    }

    fn take_child(&mut self) -> Option<Child> {
        self.stdin = None;
        self.stdout = None;
        self.idle_since = None;
        self.child.take()
    }

    fn stop(&mut self) {
        if let Some(child) = self.take_child() {
            stop_child(child);
        }
    }

    fn finish_use(&mut self) {
        if RETAINED.load(Ordering::Relaxed) {
            self.idle_since = Some(Instant::now());
        } else {
            self.stop();
        }
    }

    fn call(&mut self, op: &str, b64: Option<&str>) -> Result<String> {
        let mut req = json!({ "op": op });
        if let Some(b) = b64 {
            req["b64"] = json!(b);
        }
        let mut io = || -> std::io::Result<String> {
            let w = self.stdin.as_mut().ok_or(std::io::ErrorKind::BrokenPipe)?;
            writeln!(w, "{req}")?;
            w.flush()?;
            let mut line = String::new();
            self.stdout.as_mut().ok_or(std::io::ErrorKind::BrokenPipe)?.read_line(&mut line)?;
            Ok(line)
        };
        let reply: Option<Value> = io().ok().and_then(|l| serde_json::from_str(&l).ok());
        let Some(v) = reply else {
            self.stop();
            bail!("离线引擎异常退出");
        };
        if v["ok"] != true {
            bail!("离线引擎错误：{}", v["error"].as_str().unwrap_or("未知"));
        }
        Ok(v["text"].as_str().unwrap_or_default().to_string())
    }

    fn recognize(&mut self, mut audio: Audio, partial: Partial, cancelled: &AtomicBool) -> Result<String> {
        if !self.running() {
            self.launch()?;
        }
        self.call("begin", None)?;
        let mut pcm = Vec::new();
        let mut last = String::new();
        loop {
            let frame = audio.blocking_recv();
            if cancelled.load(Ordering::Relaxed) {
                bail!("识别已取消");
            }
            if let Some(f) = &frame {
                pcm.extend(f.iter().flat_map(|s| s.to_le_bytes()));
            }
            // 每 100ms PCM 提交一次，也提交末尾不足 100ms 的数据。
            if pcm.len() >= 3200 || (frame.is_none() && !pcm.is_empty()) {
                let b64 = base64::engine::general_purpose::STANDARD.encode(&pcm);
                pcm.clear();
                let text = self.call("chunk", Some(&b64))?;
                if !text.is_empty() && text != last {
                    partial(&text);
                    last = text;
                }
            }
            if frame.is_none() {
                return self.call("end", None);
            }
        }
    }
}

pub fn set_retained(retained: bool) {
    if RETAINED.swap(retained, Ordering::Relaxed) && !retained {
        release_idle();
    }
}

/// 由控制器共用的定时器检查，避免每个 PCM 块都创建一个休眠线程。
pub fn release_idle() {
    let Some(child) = WORKER.try_lock().ok().and_then(|mut w| {
        let expired = w.idle_since.is_some_and(|t| t.elapsed() >= IDLE_TIMEOUT);
        if !RETAINED.load(Ordering::Relaxed) || expired {
            w.take_child()
        } else {
            None
        }
    }) else { return };
    tauri::async_runtime::spawn_blocking(move || stop_child(child));
}

fn stop_child(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

struct CancelOnDrop(Arc<AtomicBool>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub struct OfflineEngine;

#[async_trait::async_trait]
impl Engine for OfflineEngine {
    async fn prewarm(&self) {
        if !RETAINED.load(Ordering::Relaxed) || !installed() {
            return;
        }
        let _ = tokio::task::spawn_blocking(|| {
            if let Ok(mut w) = WORKER.try_lock() {
                if RETAINED.load(Ordering::Relaxed) {
                    if !w.running() {
                        let _ = w.launch();
                    }
                    w.finish_use();
                }
            }
        })
        .await;
    }

    async fn run(&self, audio: Audio, partial: Partial) -> Result<String> {
        let cancelled = Arc::new(AtomicBool::new(false));
        let _cancel_on_drop = CancelOnDrop(cancelled.clone());
        tokio::task::spawn_blocking(move || {
            let mut w = WORKER.lock().unwrap();
            if cancelled.load(Ordering::Relaxed) {
                bail!("识别已取消");
            }
            let result = w.recognize(audio, partial, &cancelled);
            if result.is_err() {
                w.stop();
            } else {
                w.finish_use();
            }
            result
        })
        .await
        .map_err(|e| anyhow!("{e}"))?
    }
}

pub fn engine() -> Option<Arc<dyn Engine>> {
    SUPPORTED.then(|| Arc::new(OfflineEngine) as Arc<dyn Engine>)
}

/// 子进程入口：返回 Some(退出码) 表示本进程是 worker
pub fn worker_main() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    (args.len() >= 3 && args[1] == "--offline-worker").then(|| voicekey_hanbao::run_worker(&args[2], &dir().to_string_lossy()))
}
