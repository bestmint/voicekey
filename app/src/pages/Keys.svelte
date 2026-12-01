<script lang="ts">
  import { onDestroy } from "svelte";
  import { app, save, setRecordingId } from "../lib/store.svelte";
  import { call, holdName } from "../lib/api";
  import { shortcutName, t } from "../lib/i18n.svelte";

  const s = $derived(app.s!);
  const mac = $derived(app.info!.platform === "mac");
  const hold = $derived(shortcutName(holdName(s, app.info!.holdKeys)));
  const prefix = (m: number) =>
    (mac ? [[1, "⌃"], [2, "⌥"], [4, "⇧"], [8, "⌘"]] : [[1, "Ctrl+"], [2, "Alt+"], [4, "Shift+"], [8, "Win+"]])
      .filter(([b]) => m & (b as number)).map(([, n]) => n).join("");
  const tap = $derived(s.tapShortcut ? prefix(s.tapShortcut.mods) + shortcutName(s.tapShortcut.name) : t("未设置", "尚未設定"));

  let target = $state<"tap" | "hold">("tap");
  const rec = (t: "tap" | "hold") => app.recording && target === t;

  let revision = 0;
  let pending = Promise.resolve();
  let error = $state(false);

  // 开始和取消命令按顺序发出，取消不能越过尚未返回的开始。
  function enqueue(job: () => Promise<void>) {
    const current = revision;
    pending = pending.then(async () => { if (revision === current) await job(); }).catch(async () => {
      if (revision !== current) return;
      ++revision;
      app.recording = false;
      error = true;
      await call("record_shortcut", { on: false }).catch(() => {});
    });
  }

  function setRecording(t: "tap" | "hold", on: boolean) {
    const current = ++revision;
    target = t;
    setRecordingId(0);
    app.recording = on;
    error = false;
    enqueue(async () => {
      const id = await call<number>("record_shortcut", { on, hold: t === "hold" });
      if (revision === current) setRecordingId(id);
    });
  }
  const record = (t: "tap" | "hold") => setRecording(t, !rec(t));
  const cancel = () => { if (app.recording) setRecording(target, false); };
  onDestroy(cancel);

  async function useRightCtrl() {
    if (app.recording) {
      cancel();
      const current = revision;
      await pending;
      if (revision !== current) return;
    }
    // 0xa3 是 Windows 虚拟键码 VK_RCONTROL；这个按钮只在 Windows 上显示。
    save({ tapShortcut: { code: 0xa3, mods: 0, name: "右 Ctrl" } });
  }
</script>

<svelte:window onblur={cancel} />

<h2>{t("快捷键", "快捷鍵")}</h2>
<div class="sub">{t("两种方式可同时使用；同一个修饰键也可以既长按又点按。也支持鼠标中键和侧键，录制时按一下即可。", "兩種方式可以同時使用，同一個輔助鍵也能設定為長按和按一下。設定時也可以使用滑鼠中鍵或側鍵。")}</div>
<div class="keys">
  <div class="kcard">
    <button type="button" class="art" aria-label={t("录制长按快捷键", "設定長按快捷鍵")} aria-pressed={rec("hold")} onclick={() => record("hold")}><span class="kbd press">{rec("hold") ? t("录制中", "設定中") : hold}</span><span class="hint">{rec("hold") ? t("按住组合，再松开", "按住組合鍵再放開") : t("按住说话 · 松开结束", "按住說話 · 放開即結束")}</span></button>
    <h4>{t("长按说话", "長按說話")}</h4>
    <small>{t("适合短句，松手即识别完成", "適合短句，放開按鍵後即完成辨識")}</small>
    <select class="sel" value={s.holdKey} onchange={(e) => save({ holdKey: e.currentTarget.value })}>
      {#each app.info!.holdKeys as k}<option value={k.id}>{shortcutName(k.name)}</option>{/each}
      {#if s.holdCombo}<option value="custom">{shortcutName(s.holdCombo.name)}</option>{/if}
    </select>
    <button class="rec hold" class:active={rec("hold")} onclick={() => record("hold")}>
      {#if rec("hold")}{t("按住组合键或鼠标键再松开…（Esc 取消）", "按住組合鍵或滑鼠按鈕再放開…（按 Esc 取消）")}{:else}{t("自定义组合键，如", "自訂組合鍵，例如")} {mac ? "⌃ + ⌥" : "Ctrl + Alt"}{t("、修饰键 + 空格 或 鼠标侧键", "、輔助鍵 + 空白鍵，或滑鼠側鍵")}{/if}
    </button>
  </div>
  <div class="kcard">
    <button type="button" class="art" aria-label={t("录制点按快捷键", "設定按一下的快捷鍵")} aria-pressed={rec("tap")} onclick={() => record("tap")}>
      <span class="kbd tap">{rec("tap") ? t("录制中", "設定中") : tap}</span>
      <span class="hint">{rec("tap") ? t("按下并松开你的快捷键", "按下再放開快捷鍵") : `${t("点一下开始", "按一下開始")} · ${s.silenceStop ? t("停顿自动结束", "停頓時自動結束") : t("再点一下结束", "再按一下結束")}`}</span>
    </button>
    <h4>{t("点按说话", "按一下說話")}</h4>
    <small>{!s.tapShortcut ? t(`点下方录制框，再单独按下并松开${mac ? "右 ⌘" : "右 Ctrl"}或你想用的键`, `按一下下方的設定框，再按下並放開${mac ? "右 ⌘" : "右 Ctrl"}或你要使用的按鍵`) : s.silenceStop ? t("停顿自动结束，也可再点一次提前结束", "停頓時會自動結束，也可以再按一下提前結束") : t(`点一下 ${tap} 开始，再点一下结束`, `按一下 ${tap} 開始，再按一下結束`)}</small>
    <div class="recrow">
      <button class="rec" class:active={rec("tap")} onclick={() => record("tap")}>
        {#if rec("tap")}{t("请按下快捷键或鼠标键…（Esc 取消）", "請按下快捷鍵或滑鼠按鈕…（按 Esc 取消）")}{:else}<span class="kbd mini">{tap}</span>{t("点击后按下新的快捷键", "按一下這裡，再按新的快捷鍵")}{/if}
      </button>
      {#if s.tapShortcut && !rec("tap")}<button class="clear" title={t("关闭点按快捷键", "關閉按一下的快捷鍵")} onclick={() => save({ tapShortcut: null })}>✕</button>{/if}
    </div>
    {#if !mac && (s.tapShortcut?.code !== 0xa3 || s.tapShortcut.mods !== 0)}
      <button type="button" class="btn preset" onclick={useRightCtrl}>{t("直接用右 Ctrl", "使用右 Ctrl")}</button>
    {/if}
  </div>
</div>
{#if error}<p role="alert">{t("未能连接快捷键录制器，请重试", "無法開啟快捷鍵設定，請再試一次")}</p>{/if}
<h3>{t("点按模式", "按一下錄音")}</h3>
<div class="group">
  <div class="row">
    <div class="lbl">{t("如何结束录音", "如何結束錄音")}<small>{!s.tapShortcut ? t("可以先选结束方式；绑定上方的点按快捷键后生效。", "可以先選擇結束方式，設定上方的快捷鍵後即生效。") : s.silenceStop ? t("停顿超过设定时长即结束，也可手动提前结束", "停頓超過設定時間會自動結束，也可以手動提前結束。") : t("免按口述：停顿、移动鼠标或滚动不会结束录音。再按启动录音的快捷键即可结束。", "停頓、移動滑鼠或捲動時會繼續錄音。再按一次用來開始錄音的快捷鍵即可結束。")}</small></div>
    <div class="segc" role="group" aria-label={t("点按结束方式", "按一下錄音的結束方式")}>
      <button class:on={s.silenceStop} aria-pressed={s.silenceStop} onclick={() => save({ silenceStop: true })}>{t("静音自动结束", "停頓時自動結束")}</button>
      <button class:on={!s.silenceStop} aria-pressed={!s.silenceStop} onclick={() => save({ silenceStop: false })}>{t("再按同一快捷键结束", "再按同一快捷鍵結束")}</button>
    </div>
  </div>
  {#if !s.silenceStop && s.channel !== "all" && s.streaming}
    <div class="row"><div class="lbl"><small>{t("如需再按结束后才一次性输入，在「输出」中关闭「边说边上屏」。", "若要在結束錄音時一次輸入全文，請在「輸出」中關閉「邊說邊輸入」。")}</small></div></div>
  {/if}
  {#if s.silenceStop}
    <div class="row">
      <label class="lbl" for="tap-silence">{t("停顿时长", "停頓時間")}</label>
      <input id="tap-silence" type="range" min="1" max="5" step="0.5" value={s.silence} oninput={(e) => save({ silence: +e.currentTarget.value })} />
      <b class="val">{s.silence} 秒</b>
    </div>
  {/if}
</div>

<style>
  .keys { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .kcard { background: var(--card); border: 1px solid var(--line); border-radius: var(--r); padding: 16px; }
  .art { width: 100%; height: 86px; border: 0; border-radius: var(--rs); background: var(--card2); display: flex; align-items: center; justify-content: center; gap: 10px; margin-bottom: 12px; cursor: pointer; }
  .art[aria-pressed="true"] { outline: 2px solid var(--accent); color: var(--accent); }
  .preset { margin-top: 8px; }
  [role="alert"] { color: var(--err); }
  .hint { color: var(--fg3); }
  .kbd { min-width: 44px; height: 36px; padding: 0 10px; border-radius: 7px; background: var(--card); border: 1px solid var(--line); border-bottom-width: 3px; display: grid; place-items: center; font-weight: 600; font-size: 13px; white-space: nowrap; }
  .kbd.mini { height: 24px; min-width: 0; font-size: 12px; border-bottom-width: 2px; }
  .kbd.press { animation: press 2.4s infinite; }
  .kbd.tap { animation: tap 2.4s infinite; }
  @keyframes press { 0%, 10% { transform: none; border-bottom-width: 3px; } 15%, 70% { transform: translateY(2px); border-bottom-width: 1px; background: color-mix(in srgb, var(--accent) 18%, var(--card)); } 75%, 100% { transform: none; border-bottom-width: 3px; } }
  @keyframes tap { 0%, 8% { transform: none; } 10%, 16% { transform: translateY(2px); background: color-mix(in srgb, var(--accent) 18%, var(--card)); } 18%, 100% { transform: none; } }
  h4 { font-size: 14px; margin-bottom: 2px; }
  .kcard small { color: var(--fg2); font-size: 12px; display: block; margin-bottom: 12px; }
  .recrow { display: flex; gap: 6px; align-items: center; }
  .rec { flex: 1; display: flex; align-items: center; gap: 6px; border: 1.5px dashed var(--accent); border-radius: var(--rs); padding: 6px 10px; color: var(--fg2); cursor: pointer; background: none; text-align: left; }
  .rec.active { background: color-mix(in srgb, var(--accent) 10%, transparent); color: var(--accent); }
  .rec.hold { width: 100%; margin-top: 8px; font-size: 12px; }
  .clear { border: 0; background: none; color: var(--fg3); cursor: pointer; font-size: 13px; padding: 4px; }
  input[type="range"] { accent-color: var(--accent); width: 180px; }
  .val { width: 48px; }
</style>
