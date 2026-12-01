//! 微信输入法离线识别：直接加载官方模型包（xnet），纯 Rust 推理，全平台可用
mod fbank;
mod kernels;
mod model;
pub mod pack;
mod stream;
mod xnet;

pub use model::Model;
pub use stream::Stream;

use anyhow::Result;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};
use voicekey_core::{Audio, Engine, Partial};

/// 中间结果最小间隔（特征帧，10ms/帧）；另外间隔不少于上次计算耗时的 3 倍，慢机器上自动降频
const PARTIAL_EVERY: usize = 30;

static CACHE: Mutex<Option<(PathBuf, Arc<Model>)>> = Mutex::new(None);

pub fn load(dir: &Path) -> Result<Arc<Model>> {
    let mut c = CACHE.lock().unwrap();
    if let Some((d, m)) = c.as_ref() {
        if d == dir {
            return Ok(m.clone());
        }
    }
    let m = Arc::new(Model::load(dir)?);
    *c = Some((dir.to_path_buf(), m.clone()));
    Ok(m)
}

pub struct LocalEngine {
    pub dir: PathBuf,
}

#[async_trait::async_trait]
impl Engine for LocalEngine {
    async fn run(&self, audio: Audio, partial: Partial) -> Result<String> {
        let dir = self.dir.clone();
        tokio::task::spawn_blocking(move || Ok(recognize(load(&dir)?, audio, partial))).await?
    }

    async fn prewarm(&self) {
        let dir = self.dir.clone();
        let _ = tokio::task::spawn_blocking(move || load(&dir)).await;
    }
}

fn recognize(model: Arc<Model>, mut audio: Audio, partial: Partial) -> String {
    let mut s = Stream::new(model);
    let mut last = String::new();
    let (mut done, mut cost) = (Instant::now(), Duration::ZERO);
    while let Some(f) = audio.blocking_recv() {
        s.push(&f);
        while let Ok(f) = audio.try_recv() {
            s.push(&f);
        }
        if s.fresh() >= PARTIAL_EVERY && done.elapsed() >= cost * 3 {
            let t0 = Instant::now();
            let t = s.partial();
            (done, cost) = (Instant::now(), t0.elapsed());
            if !t.is_empty() && t != last {
                partial(&t);
                last = t;
            }
        }
    }
    s.finish()
}

const MODEL_IDLE_LIMIT: Duration = Duration::from_secs(60);

/// Desktop engine with a cache limited to the currently selected recognition channels.
pub struct ManagedLocalEngine {
    dir: PathBuf,
    cache: Arc<RetainedCache<Model>>,
}

impl ManagedLocalEngine {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, cache: Arc::new(RetainedCache::new()) }
    }

    pub fn set_retained(&self, retained: bool) {
        self.cache.set_retained(retained);
    }

    pub fn release_idle(&self) {
        self.cache.release_idle(Instant::now());
    }
}

#[async_trait::async_trait]
impl Engine for ManagedLocalEngine {
    async fn run(&self, audio: Audio, partial: Partial) -> Result<String> {
        let (dir, cache) = (self.dir.clone(), self.cache.clone());
        tokio::task::spawn_blocking(move || {
            let lease = cache
                .acquire(None, || Model::load(&dir))?
                .expect("recognition may always load the model");
            Ok(recognize(lease.model.clone(), audio, partial))
        })
        .await?
    }

    async fn prewarm(&self) {
        let Some(epoch) = self.cache.prewarm_epoch() else { return };
        let (dir, cache) = (self.dir.clone(), self.cache.clone());
        let _ = tokio::task::spawn_blocking(move || {
            let _lease = cache.acquire(Some(epoch), || Model::load(&dir));
        })
        .await;
    }
}

struct CacheState<T> {
    retained: bool,
    selection_epoch: u64,
    users: usize,
    model: Weak<T>,
    cached: Option<Arc<T>>,
    idle_until: Option<Instant>,
}

impl<T> CacheState<T> {
    fn accepts(&self, prewarm: Option<u64>) -> bool {
        prewarm.is_none_or(|epoch| self.retained && self.selection_epoch == epoch)
    }
}

struct RetainedCache<T> {
    state: Mutex<CacheState<T>>,
    loading: Mutex<()>,
}

impl<T: Send + Sync + 'static> RetainedCache<T> {
    fn new() -> Self {
        Self {
            state: Mutex::new(CacheState {
                retained: false,
                selection_epoch: 0,
                users: 0,
                model: Weak::new(),
                cached: None,
                idle_until: None,
            }),
            loading: Mutex::new(()),
        }
    }

    fn set_retained(&self, retained: bool) {
        let retired = {
            let mut state = self.state.lock().unwrap();
            if state.retained == retained {
                return;
            }
            state.retained = retained;
            state.selection_epoch = state.selection_epoch.wrapping_add(1);
            state.idle_until = None;
            if retained && state.users != 0 {
                state.cached = state.model.upgrade();
                None
            } else {
                state.cached.take()
            }
        };
        Self::dispose(retired);
    }

    fn prewarm_epoch(&self) -> Option<u64> {
        let state = self.state.lock().unwrap();
        state.retained.then_some(state.selection_epoch)
    }

    fn acquire(
        self: &Arc<Self>,
        prewarm: Option<u64>,
        load: impl FnOnce() -> Result<T>,
    ) -> Result<Option<ModelLease<T>>> {
        // Serialize model loads without blocking selection updates on model I/O.
        let _loading = self.loading.lock().unwrap();
        let model = {
            let state = self.state.lock().unwrap();
            if !state.accepts(prewarm) {
                return Ok(None);
            }
            state.model.upgrade()
        };
        let model = match model {
            Some(model) => model,
            None => Arc::new(load()?),
        };

        let mut state = self.state.lock().unwrap();
        if !state.accepts(prewarm) {
            return Ok(None);
        }
        state.idle_until = None;
        state.users += 1;
        state.model = Arc::downgrade(&model);
        if state.retained && state.cached.is_none() {
            state.cached = Some(model.clone());
        }
        Ok(Some(ModelLease { model, cache: self.clone() }))
    }

    fn release(&self) {
        let mut state = self.state.lock().unwrap();
        state.users -= 1;
        if state.users == 0 && state.cached.is_some() {
            state.idle_until = Some(Instant::now() + MODEL_IDLE_LIMIT);
        }
    }

    fn release_idle(&self, now: Instant) {
        let retired = {
            let mut state = self.state.lock().unwrap();
            if state.idle_until.is_none_or(|deadline| now < deadline) {
                return;
            }
            state.idle_until = None;
            state.cached.take()
        };
        Self::dispose(retired);
    }

    fn dispose(model: Option<Arc<T>>) {
        if let (Some(model), Ok(runtime)) = (model, tokio::runtime::Handle::try_current()) {
            // Unmapping a model should not delay the settings or async controller thread.
            runtime.spawn_blocking(move || drop(model));
        }
    }
}

struct ModelLease<T: Send + Sync + 'static> {
    model: Arc<T>,
    cache: Arc<RetainedCache<T>>,
}

impl<T: Send + Sync + 'static> Drop for ModelLease<T> {
    fn drop(&mut self) {
        self.cache.release();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn selection_changes_discard_a_stale_prewarm() {
        let cache = Arc::new(RetainedCache::new());
        cache.set_retained(true);
        let epoch = cache.prewarm_epoch().unwrap();
        let prewarm = cache
            .acquire(Some(epoch), || {
                cache.set_retained(false);
                cache.set_retained(true);
                Ok(42)
            })
            .unwrap();
        assert!(prewarm.is_none());
        assert!(cache.state.lock().unwrap().cached.is_none());
        assert!(cache
            .acquire(Some(epoch), || panic!("stale prewarm started loading"))
            .unwrap()
            .is_none());
    }

    #[tokio::test]
    async fn idle_timeout_is_measured_from_the_last_recognition() {
        let cache = Arc::new(RetainedCache::new());
        cache.set_retained(true);
        drop(cache.acquire(None, || Ok(42)).unwrap());
        let old_deadline = cache.state.lock().unwrap().idle_until.unwrap();

        let lease = cache
            .acquire(None, || panic!("model should be cached"))
            .unwrap()
            .unwrap();
        assert_eq!(*lease.model, 42);
        cache.release_idle(old_deadline);
        assert!(cache.state.lock().unwrap().cached.is_some());
        drop(lease);

        let deadline = cache.state.lock().unwrap().idle_until.unwrap();
        cache.release_idle(deadline - Duration::from_secs(1));
        assert!(cache.state.lock().unwrap().cached.is_some());

        cache.release_idle(deadline);
        assert!(cache.state.lock().unwrap().cached.is_none());
    }

    #[tokio::test]
    async fn deselection_drops_the_cache_without_interrupting_active_recognition() {
        let cache = Arc::new(RetainedCache::new());
        cache.set_retained(true);
        let first = cache.acquire(None, || Ok(42)).unwrap().unwrap();
        cache.set_retained(false);
        let second = cache
            .acquire(None, || panic!("active model should be reusable"))
            .unwrap()
            .unwrap();
        assert!(Arc::ptr_eq(&first.model, &second.model));
        assert!(cache.state.lock().unwrap().cached.is_none());

        cache.set_retained(true);
        assert!(cache.state.lock().unwrap().cached.is_some());
        cache.set_retained(false);

        drop((first, second));
        let state = cache.state.lock().unwrap();
        assert_eq!(state.users, 0);
        assert!(state.cached.is_none());
        assert!(state.idle_until.is_none());
    }
}
