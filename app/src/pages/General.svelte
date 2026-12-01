<script lang="ts">
  import { onMount } from "svelte";
  import { app, save, refreshPerms } from "../lib/store.svelte";
  import { call } from "../lib/api";
  import { t, uiMessage } from "../lib/i18n.svelte";
  import Perms from "./Perms.svelte";

  let { rerun }: { rerun: () => void } = $props();
  const s = $derived(app.s!);
  const info = $derived(app.info!);
  const u = $derived(app.update);
  const themes = $derived([["system", t("跟随系统", "依系統設定")], ["light", t("浅色", "淺色")], ["dark", t("深色", "深色")]]);

  onMount(() => {
    const iv = setInterval(refreshPerms, 1000);
    return () => clearInterval(iv);
  });
</script>

<h2>{t("通用", "通用")}</h2>
<div class="sub">{info.platform === "mac" ? t("语言、外观、权限与更新。", "語言、外觀、權限與更新。") : "启动、权限与更新。"}</div>
<div class="group">
  {#if info.platform === "mac"}
    <div class="row">
      <div class="lbl">{t("界面语言", "介面語言")}</div>
      <div class="segc" role="group" aria-label={t("界面语言", "介面語言")}>
        <button type="button" lang="zh-TW" class:on={s.interfaceLanguage === "zh-TW"} aria-pressed={s.interfaceLanguage === "zh-TW"} onclick={() => save({ interfaceLanguage: "zh-TW" })}>繁體中文</button>
        <button type="button" lang="zh-CN" class:on={s.interfaceLanguage === "zh-CN"} aria-pressed={s.interfaceLanguage === "zh-CN"} onclick={() => save({ interfaceLanguage: "zh-CN" })}>简体中文</button>
      </div>
    </div>
  {/if}
  <div class="row">
    <div class="lbl">{t("开机自动启动", "登入時自動啟動")}</div>
    <button class="sw" class:on={s.autostart} onclick={() => save({ autostart: !s.autostart })} aria-label={t("开机自动启动", "登入時自動啟動")}></button>
  </div>
  <div class="row">
    <div class="lbl">{t("界面外观", "介面外觀")}</div>
    <div class="segc">
      {#each themes as [k, v]}<button class:on={s.theme === k} onclick={() => save({ theme: k })}>{v}</button>{/each}
    </div>
  </div>
</div>
{#if info.platform === "mac"}
  <h3>{t("权限", "權限")}</h3>
  <div class="group"><Perms /></div>
{/if}
<h3>{t("关于", "關於")}</h3>
<div class="group">
  <div class="row">
    <div class="lbl">VoiceKey {info.version}<small>{info.platform === "mac" ? "macOS" : "Windows"} · {info.arch}
      {#if u.state === "disabled"} · {t("更新功能已暂停", "更新功能暫停")}
      {:else if u.state === "available"} · {t(`新版本 v${u.version} 可用`, `有新版本 v${u.version} 可用`)}
      {:else if u.state === "latest"} · 已是最新版本
      {:else if u.state === "error"} · {t("更新失败：", "更新失敗：")}{uiMessage(u.error ?? "")}{/if}</small></div>
    {#if u.state === "available"}
      <button class="btn pri" onclick={() => call("update_install")}>{t("更新并重启", "更新並重新啟動")}</button>
    {:else if u.state === "downloading"}
      <button class="btn" disabled>{t("下载中", "下載中")} {u.progress ?? 0}%</button>
    {:else if u.state !== "disabled"}
      <button class="btn" disabled={u.state === "checking"} onclick={() => call("update_check")}>{u.state === "checking" ? t("检查中…", "檢查中…") : t("检查更新", "檢查更新")}</button>
    {/if}
  </div>
  <div class="row">
    <div class="lbl">{t("重新运行首次引导", "重新開啟初始設定")}</div>
    <button class="btn" onclick={rerun}>{t("打开", "開啟")}</button>
  </div>
</div>
