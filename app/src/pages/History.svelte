<script lang="ts">
  import { onMount } from "svelte";
  import { app, save } from "../lib/store.svelte";
  import { call, on, type HistoryEntry } from "../lib/api";
  import { t, locale, channelInfo } from "../lib/i18n.svelte";

  const s = $derived(app.s!);
  let list = $state<HistoryEntry[]>([]);
  let limit = $state<number | undefined>(app.s!.historyLimit);
  let copied = $state(-1);

  onMount(() => {
    call<HistoryEntry[]>("get_recognition_history").then((v) => (list = v));
    const off = on<HistoryEntry[]>("history", (v) => (list = v));
    return () => off.then((f) => f());
  });

  function commitLimit() {
    const n = Math.round(limit ?? 0);
    if (!Number.isFinite(n) || n < 1 || n > 100) return (limit = s.historyLimit);
    limit = n;
    if (n !== s.historyLimit) save({ historyLimit: n });
  }

  async function copy(i: number) {
    await navigator.clipboard.writeText(list[i].text);
    copied = i;
    setTimeout(() => copied === i && (copied = -1), 1200);
  }

  const time = (ts: number) => new Date(ts).toLocaleString(app.info?.platform === "mac" ? locale() : undefined, { month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", second: "2-digit" });
</script>

<h2>{t("识别历史", "辨識記錄")}</h2>
<div class="sub">{t("保留最近几次识别结果，没输入进去时可在这里找回。只存内存，退出即清空。", "如果文字未成功輸入，可以在這裡找回近期的辨識結果。記錄暫存在記憶體中，結束 VoiceKey 時會清除。")}</div>
<div class="group">
  <div class="row">
    <div class="lbl">{t("保留识别历史", "保留辨識記錄")}<small>{s.historyEnabled ? t("识别结果会暂存在本机内存中", "辨識結果會暫存在記憶體中") : t("已关闭，不保留任何识别结果", "辨識記錄已關閉")}</small></div>
    <button class="sw" class:on={s.historyEnabled} onclick={() => save({ historyEnabled: !s.historyEnabled })} aria-label={t("保留识别历史", "保留辨識記錄")}></button>
  </div>
  {#if s.historyEnabled}
    <div class="row">
      <label class="lbl" for="history-limit">{t("保留条数", "保留筆數")}<small>{t("1～100 条，超出后丢弃最早的记录", "可保留 1 到 100 筆，超過上限時會移除最舊的記錄")}</small></label>
      <input id="history-limit" class="in" type="number" min="1" max="100" step="1" bind:value={limit} onblur={commitLimit} onkeydown={(e) => { if (e.key === "Enter") e.currentTarget.blur(); }} />
    </div>
  {/if}
</div>
{#if s.historyEnabled}
  <h3>{t("最近记录", "最近的記錄")}</h3>
  <div class="group">
    {#each list as e, i}
      <button class="row item" onclick={() => copy(i)} title={t("点击复制", "按一下即可複製")}>
        <div class="lbl">
          <span class="text">{e.text}</span>
          <small>{time(e.ts)} · {channelInfo(e.channel)?.name ?? e.channel}{#if !e.delivered} · <span class="err">{t("未输入", "未輸入")}</span>{/if}</small>
        </div>
        <span class="hint">{copied === i ? t("已复制", "已複製") : t("复制", "複製")}</span>
      </button>
    {:else}
      <div class="row"><div class="lbl"><small>{t("暂无记录", "目前沒有記錄")}</small></div></div>
    {/each}
  </div>
  {#if list.length}
    <div class="foot"><button class="btn" onclick={() => call("clear_recognition_history")}>{t("清空", "清除記錄")}</button></div>
  {/if}
{/if}

<style>
  .in { width: 90px; flex: none; border: 1px solid var(--line); background: var(--card2); border-radius: var(--rs); padding: 5px 10px; outline: none; -webkit-user-select: text; user-select: text; cursor: text; }
  .in:focus { border-color: var(--accent); }
  .item { width: 100%; border: 0; background: none; text-align: left; cursor: pointer; }
  .item:hover { background: var(--card2); }
  .item + .item { border-top: 1px solid var(--line); }
  .text { display: block; white-space: pre-wrap; word-break: break-word; }
  .hint { flex: none; font-size: 11.5px; color: var(--fg3); }
  .foot { display: flex; justify-content: flex-end; margin-top: 10px; }
</style>
