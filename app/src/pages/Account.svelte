<script lang="ts">
  import { app } from "../lib/store.svelte";
  import { call, type Channel } from "../lib/api";
  import { t, channelInfo, loginInfo, uiMessage } from "../lib/i18n.svelte";

  let { ch }: { ch: Channel } = $props();
  const info = $derived(loginInfo(ch)!);
  const on = $derived(app.accounts[ch] ?? false);
  let cookie = $state("");
  let busy = $state(false);
  let err = $state("");

  async function login() {
    err = "";
    try {
      await call("account_login", { ch });
    } catch (e) {
      err = String(e);
    }
  }

  async function submit() {
    busy = true;
    err = "";
    try {
      await call("account_save", { ch, value: cookie });
      cookie = "";
    } catch (e) {
      err = String(e);
    } finally {
      busy = false;
    }
  }

  function logout() {
    err = "";
    call("account_logout", { ch });
  }
</script>

<h3>{t(`${channelInfo(ch).name}账号`, `${channelInfo(ch).name}帳號`)}</h3>
<div class="group">
  <div class="row">
    <div class="lbl">
      {#if on}<span class="ok">● {t("已登录", "已登入")}</span>{:else}{t("未登录", "未登入")}{/if}
      <small>{t(`在弹出的官方网页登录${info.account}账号，完成后窗口自动关闭。登录 Cookie 只保存在本机`, `請在開啟的官方網頁登入${info.account}帳號。登入後視窗會自動關閉，登入 Cookie 只會儲存在這部電腦。`)}</small>
    </div>
    {#if on}<button class="btn" onclick={logout}>{t("退出登录", "登出")}</button>{:else}<button class="btn pri" onclick={login}>{t("登录", "登入")}</button>{/if}
  </div>
  {#if !on}
    <div class="row">
      <div class="lbl">{t("或手动粘贴登录 Cookie", "或手動貼上登入 Cookie")}<small>{info.cookie}</small></div>
      <input class="in" type="password" autocomplete="off" spellcheck="false" aria-label="Cookie" placeholder="Cookie" bind:value={cookie} />
      <button class="btn" disabled={busy || !cookie.trim()} onclick={submit}>{busy ? t("验证中…", "驗證中…") : t("保存", "儲存")}</button>
    </div>
  {/if}
  {#if err && !on}<div class="row"><small class="err">{uiMessage(err)}</small></div>{/if}
</div>

<style>
  .in { width: 200px; flex: none; border: 1px solid var(--line); background: var(--card2); border-radius: var(--rs); padding: 5px 10px; outline: none; -webkit-user-select: text; user-select: text; cursor: text; }
  .in:focus { border-color: var(--accent); }
  .in::placeholder { color: var(--fg3); }
  .lbl small { word-break: break-all; -webkit-user-select: text; user-select: text; }
</style>
