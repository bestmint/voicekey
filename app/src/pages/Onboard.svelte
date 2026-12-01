<script lang="ts">
  import { onMount } from "svelte";
  import { app, save, refreshPerms, refreshMics } from "../lib/store.svelte";
  import { call, holdName } from "../lib/api";
  import { shortcutName, t } from "../lib/i18n.svelte";
  import Logo from "../lib/Logo.svelte";
  import Perms from "./Perms.svelte";
  import Wave from "../lib/Wave.svelte";

  let { done }: { done: () => void } = $props();
  const mac = app.info!.platform === "mac";
  const steps = mac ? ["perm", "mic", "try"] : ["mic", "try"];
  let i = $state(0);
  const step = $derived(steps[i]);
  const hold = $derived(shortcutName(holdName(app.s!, app.info!.holdKeys)));
  const tap = $derived(app.s!.tapShortcut ? shortcutName(app.s!.tapShortcut.name) : "");

  onMount(() => {
    refreshMics();
    const iv = setInterval(refreshPerms, 1000);
    // 引导页退到后台时不能继续占麦；回到麦克风步骤才恢复电平表。
    const onFocus = () => {
      refreshMics();
      if (step === "mic") call("meter", { on: true });
    };
    const onBlur = () => {
      call("meter", { on: false });
    };
    window.addEventListener("focus", onFocus);
    window.addEventListener("blur", onBlur);
    return () => {
      clearInterval(iv);
      window.removeEventListener("focus", onFocus);
      window.removeEventListener("blur", onBlur);
      call("meter", { on: false });
    };
  });

  $effect(() => {
    call("meter", { on: step === "mic" });
  });

  function next() {
    if (i < steps.length - 1) i++;
    else {
      save({ onboarded: true });
      done();
    }
  }
</script>

<div class="ob">
  <div class="drag" data-tauri-drag-region></div>
  <div class="steps">{#each steps as _, k}<i class:on={k <= i}></i>{/each}</div>
  {#if i === 0}<div class="hero"><Logo /></div>{/if}
  {#if step === "perm"}
    <h2>{t("授予两项权限", "授予兩項權限")}</h2>
    <div class="sub">{t("VoiceKey 需要监听快捷键并把文字打到光标处。授权后状态会自动刷新。", "VoiceKey 需要偵測快捷鍵，並在游標處輸入文字。授權後會自動更新狀態。")}</div>
    <div class="group left"><Perms /></div>
  {:else if step === "mic"}
    <h2>{t("试试麦克风", "測試麥克風")}</h2>
    <div class="sub">{t("说几句话，看看声波是否跟着起伏。", "說幾句話，看看聲波會不會跟著變化。")}</div>
    <div class="big"><Wave level={app.level} height={64} /></div>
    <div class="group left">
      <div class="row">
        <div class="lbl">{t("输入设备", "輸入裝置")}</div>
        <select class="sel" value={app.s!.mic} onchange={(e) => { save({ mic: e.currentTarget.value }); call("meter", { on: true }); }}>
          <option value="">{t("系统默认", "系統預設")}</option>
          {#each app.mics as m}<option value={m}>{m}</option>{/each}
        </select>
      </div>
    </div>
  {:else}
    <h2>{t("按住快捷键说一句", "按住快捷鍵說一句話")}</h2>
    <div class="sub">{t("点一下下面的输入框，按住", "按一下下方的輸入框，再按住")} <b>{hold}</b> {t("说「你好 VoiceKey」，松开即上屏。", "說「你好 VoiceKey」。放開按鍵後就會輸入文字。")}</div>
    <textarea class="try" placeholder={t("在这里试一试", "在這裡試試看")}></textarea>
    {#if tap}<div class="tip">{t("也可以点按", "也可以按一下")} <b>{tap}</b>，{app.s!.silenceStop ? t("停顿后自动结束", "停頓後會自動結束錄音") : t("再点一次结束", "再按一下即可結束錄音")}</div>{/if}
  {/if}
  <div class="nav">
    <button class="btn" style:visibility={i ? "visible" : "hidden"} onclick={() => i--}>上一步</button>
    <button class="btn pri" onclick={next}>{i === steps.length - 1 ? t("开始使用", "開始使用") : t("继续", "繼續")}</button>
  </div>
</div>

<style>
  .ob { height: 100vh; display: flex; flex-direction: column; align-items: center; padding: 0 140px 32px; text-align: center; }
  .drag { height: 28px; width: 100%; flex: none; }
  .steps { display: flex; gap: 8px; margin: 16px 0 26px; }
  .steps i { width: 28px; height: 4px; border-radius: 2px; background: var(--line); }
  .steps i.on { background: var(--accent); }
  .hero { width: 72px; height: 72px; border-radius: 18px; background: #171a2e; display: grid; place-items: center; margin-bottom: 16px; box-shadow: 0 10px 30px rgba(80, 60, 200, 0.35); }
  .hero :global(svg) { width: 52px; height: 52px; }
  h2 { font-size: 22px; font-weight: 650; }
  .sub { color: var(--fg2); max-width: 440px; margin: 6px auto 22px; }
  .left { text-align: left; width: 100%; }
  .big { width: 100%; height: 72px; border-radius: var(--r); background: var(--card); border: 1px solid var(--line); margin-bottom: 12px; padding: 4px 8px; }
  .try { width: 100%; height: 96px; resize: none; border: 1px solid var(--line); background: var(--card); border-radius: var(--rs); padding: 12px 14px; font-size: 14px; outline: none; -webkit-user-select: text; user-select: text; }
  .try:focus { border-color: var(--accent); }
  .tip { margin-top: 12px; color: var(--fg2); font-size: 12px; }
  .nav { margin-top: auto; width: 100%; display: flex; justify-content: space-between; }
</style>
