<script lang="ts">
  import { app } from "../lib/store.svelte";
  import { call } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  const p = $derived(app.perms);
</script>

<div class="row">
  <div class="lbl">{t("辅助功能", "輔助使用")}<small>{t("监听快捷键、把文字打到光标处", "偵測快捷鍵，並在游標處輸入文字")}</small></div>
  {#if p.accessibility}<span class="ok">● {t("已授权", "已授權")}</span>
  {:else}<button class="btn pri" onclick={() => call("perm_action", { kind: "accessibility" })}>{t("去授权", "開啟系統設定")}</button>{/if}
</div>
<div class="row">
  <div class="lbl">{t("麦克风", "麥克風")}<small>{t("录制语音用于识别", "錄製語音以進行辨識")}</small></div>
  {#if p.mic === "granted"}<span class="ok">● {t("已授权", "已授權")}</span>
  {:else if p.mic === "undetermined"}<button class="btn pri" onclick={() => call("perm_action", { kind: "mic-request" })}>{t("授权", "授權")}</button>
  {:else}<button class="btn pri" onclick={() => call("perm_action", { kind: "mic" })}>{t("去授权", "開啟系統設定")}</button>{/if}
</div>
