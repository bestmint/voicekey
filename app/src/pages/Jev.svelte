<script lang="ts">
  import { app, save } from "../lib/store.svelte";
  import { call, type JevConfig, type JevTested } from "../lib/api";
  import { t, uiMessage } from "../lib/i18n.svelte";

  const modes = $derived([["off", t("关闭", "關閉")], ["official", "官方格式"], ["yce", t("自定义格式", "自訂格式")]] as const);
  // 输入框绑本地草稿，失焦才写回设置
  let d = $state<JevConfig>({ ...app.s!.jev });
  const thresholds = $derived([["half", t("半数", "半數")], ["twoThirds", t("三分之二（推荐）", "三分之二（建議）")], ["all", "全部"]] as const);
  let waitSeconds = $state<number | undefined>(d.selectionWaitMs / 1000);
  let waitError = $state(false);
  let busy = $state(false);
  let result = $state<{ ok: true; value: JevTested } | { ok: false; error: string } | null>(null);

  function selectedText({ index, text, ms, alias, key }: JevTested) {
    const details = `${text} · ${ms}ms · ${alias} · ${key}`;
    return t(`选中第 ${index + 1} 条：${details}`, `已選取第 ${index + 1} 筆 · ${details}`);
  }

  type Row = { addr: string; key: string };
  // pool → 行：跳过空行、# 注释和 core 也会跳过的坏行；alias 丢弃，地址存原文不补全
  const parsePool = (text: string): Row[] =>
    text
      .split("\n")
      .map((l) => l.trim())
      .filter((l) => l !== "" && !l.startsWith("#"))
      .flatMap((l) => {
        const parts = l.split("|").map((s) => s.trim());
        return parts.length >= 2 && parts.length <= 3 && parts[1] !== "" ? [{ addr: parts[2] ?? "", key: parts[1] }] : [];
      });
  const clean = (s: string) => s.replace(/[|\r\n]/g, "").trim();
  const hostOf = (addr: string) => {
    if (addr === "") return "official";
    try {
      return new URL(addr.includes("://") ? addr : "https://" + addr).hostname || "custom";
    } catch {
      return "custom";
    }
  };
  // 行 → 多行「别名|key|endpoint」存储格式；key 空的行不写；别名取地址 host，空地址用 official，重名追加 -2、-3
  const toPool = (rows: Row[]): string => {
    const seen = new Map<string, number>();
    const lines: string[] = [];
    for (const r of rows) {
      const addr = clean(r.addr);
      const key = clean(r.key);
      if (key === "") continue;
      const base = hostOf(addr);
      const n = (seen.get(base) ?? 0) + 1;
      seen.set(base, n);
      lines.push(`${n === 1 ? base : `${base}-${n}`}|${key}|${addr}`);
    }
    return lines.join("\n");
  };
  const blank = (): Row => ({ addr: "", key: "" });
  let rows = $state<Row[]>(parsePool(d.pool).length ? parsePool(d.pool) : [blank()]);

  const hasKey = $derived(d.key.trim() !== "");
  const hasPool = $derived(rows.some((r) => r.key.trim() !== ""));
  const commit = () => save({ jev: { ...d } });
  const commitWait = () => {
    if (waitSeconds === undefined || !Number.isFinite(waitSeconds) || waitSeconds < 0.5 || waitSeconds > 5 || !Number.isInteger(waitSeconds * 2)) {
      waitSeconds = d.selectionWaitMs / 1000;
      waitError = true;
      return;
    }
    d.selectionWaitMs = Math.round(waitSeconds * 1000);
    waitError = false;
    commit();
  };
  const resetSelection = () => {
    d.selectionThreshold = "twoThirds";
    d.selectionWaitMs = 2500;
    waitSeconds = 2.5;
    waitError = false;
    commit();
  };
  const syncPool = () => {
    d.pool = toPool(rows);
    commit();
  };
  const setMode = (m: JevConfig["mode"]) => {
    d.mode = m;
    result = null;
    commit();
  };

  async function test() {
    d.pool = toPool(rows);
    busy = true;
    result = null;
    try {
      const value = await call<JevTested>("jev_test", { config: { ...d } });
      result = { ok: true, value };
    } catch (e) {
      result = { ok: false, error: String(e) };
    } finally {
      busy = false;
    }
  }
</script>

<h3>{t("智能选择（Jev / OpenAI Decisions）", "智慧選擇（Jev / OpenAI Decisions）")}</h3>
<div class="group">
  <div class="row">
    <div class="lbl">{t("从多渠道原始转写中挑一条上屏，不改写", "從各服務的辨識結果中選出一筆並直接採用")}<small>{t("使用 OpenAI Decisions 时选「官方格式」，并关闭上方的 LLM 融合定稿。只发送候选文字，不发送音频或渠道名；选择失败时由你手选。", "使用 OpenAI Decisions 時，請選擇「官方格式」，並關閉上方的 LLM 整合定稿。只會傳送候選文字。自動選擇失敗時，可以手動選取。")}</small></div>
    <div class="segc">
      {#each modes as [k, v]}<button class:on={d.mode === k} onclick={() => setMode(k)}>{v}</button>{/each}
    </div>
  </div>
  {#if d.mode === "official"}
    <div class="row">
      <div class="lbl">API Key{#if !hasKey}<small class="err">{t("请先填写 API Key，否则不会触发", "請先填寫 API Key，才能使用智慧選擇")}</small>{/if}</div>
      <input class="in" type="password" autocomplete="off" spellcheck="false" aria-label="API Key" placeholder="apikey_xxx" bind:value={d.key} onblur={commit} />
    </div>
    <div class="row">
      <div class="lbl">{t("端点", "端點")}<small>{t("Jev 留空使用默认端点；使用 OpenAI Key 时请填写 https://api.openai.com/v1/decisions", "留空會使用 Jev 的預設端點。使用 OpenAI Key 時，請填寫 https://api.openai.com/v1/decisions")}</small></div>
      <input class="in" type="text" spellcheck="false" aria-label={t("端点", "端點")} placeholder="https://api.typesafe.ai" bind:value={d.endpoint} onblur={commit} />
    </div>
    <div class="row">
      <div class="lbl">模型<small>{t("留空时，OpenAI Decisions 使用 gpt-6-luna，Jev 使用 jev-latest", "留空時，OpenAI Decisions 會使用 gpt-6-luna，Jev 會使用 jev-latest")}</small></div>
      <input class="in" type="text" spellcheck="false" aria-label="模型" placeholder="jev-latest" bind:value={d.model} onblur={commit} />
    </div>
  {:else if d.mode === "yce"}
    <div class="row col">
      {#each rows as r, i}
        <div class="pair">
          <input class="in" type="text" spellcheck="false" aria-label={t("地址", "網址")} placeholder="https://api.typesafe.ai（可留空）" bind:value={r.addr} onblur={syncPool} />
          <input class="in" type="password" autocomplete="off" spellcheck="false" aria-label={t("密钥", "金鑰")} placeholder={t("密钥", "金鑰")} bind:value={r.key} onblur={syncPool} />
          <button class="btn" onclick={() => { rows.splice(i, 1); if (!rows.length) rows.push(blank()); syncPool(); }}>{t("删除", "刪除")}</button>
        </div>
      {/each}
      <button class="btn" onclick={() => rows.push(blank())}>{t("添加一组", "新增一組")}</button>
      <small>{t("从上到下依次尝试，一组用不了自动换下一组；地址可留空（用官方端点），只填域名会自动补全为 …/v1/systemone，OpenAI 官方 /v1/decisions 使用 OpenAI 协议，其他 /decisions 保留 Jev 协议", "依序嘗試每一組，失敗時會自動切換到下一組。網址留空會使用官方端點，只填網域會自動加上 /v1/systemone。OpenAI 官方的 /v1/decisions 端點使用 OpenAI 通訊協定，其餘 /decisions 端點使用 Jev 通訊協定。")}</small>
      {#if !hasPool}<small class="err">{t("至少填一组密钥，否则不会触发", "請填寫至少一組金鑰，才能使用智慧選擇")}</small>{/if}
    </div>
  {/if}
  {#if d.mode !== "off"}
    <details class="selection">
      <summary>{t("选择时机", "選擇時機")} <span>{thresholds.find(([value]) => value === d.selectionThreshold)?.[1]} · {d.selectionWaitMs / 1000} 秒</span></summary>
      <div class="row">
        <label class="lbl" for="jev-threshold">{t("提前评选门槛", "提前選擇門檻")}<small>{t("参与渠道中达到该比例定稿，即开始选择；按渠道数向上取整", "完成辨識的服務達到指定比例時即開始選擇。所需服務數會無條件進位。")}</small></label>
        <select id="jev-threshold" class="in" bind:value={d.selectionThreshold} onchange={commit}>
          {#each thresholds as [value, label]}<option {value}>{label}</option>{/each}
        </select>
      </div>
      <div class="row">
        <label class="lbl" for="jev-wait">{t("候选补齐等待时间", "等待其他候選結果的時間上限")}<small>{t("未达到门槛时，从停录后首条可用定稿起最多再等多久", "若尚未達到門檻，從錄音結束後第一筆可用結果出現時起算。")}</small></label>
        <div class="wait-input"><input id="jev-wait" class="in" type="number" min="0.5" max="5" step="0.5" bind:value={waitSeconds} onblur={commitWait} onkeydown={(e) => { if (e.key === "Enter") e.currentTarget.blur(); }} aria-describedby="jev-wait-hint" /><span>秒</span></div>
      </div>
      <div class="selection-note" id="jev-wait-hint">
        {#if waitError}<p class="err" role="alert">{t("请输入 0.5～5 秒，步长为 0.5 秒；已恢复上次保存的值", "請輸入 0.5 到 5 秒之間的數值，以 0.5 秒為一個單位。已恢復上次儲存的值。")}</p>{/if}
        <p>{t("范围 0.5～5 秒。所有渠道提前结束时立即选择；门槛选“全部”仍受此等待上限限制。没有定稿时保留识别超时兜底，等待时间不包含 Jev 请求耗时。", "可設定 0.5 到 5 秒。所有服務提前完成時會立即選擇。門檻設為「全部」時，仍會套用這個時間上限。若沒有任何最終辨識結果，會沿用辨識逾時機制。Jev 的處理時間另計。")}</p>
        <div class="selection-footer"><span>{t("下一次录音生效（含续录）；用户手选始终优先。", "下次錄音或繼續錄音時生效。手動選取的結果優先。")}</span><button class="btn" onclick={resetSelection}>{t("恢复默认", "恢復預設")}</button></div>
      </div>
    </details>
    <div class="row">
      <div class="lbl">
        {#if result}<small class={result.ok ? "ok" : "err"}>{result.ok ? selectedText(result.value) : uiMessage(result.error)}</small>{:else}<small>{t("用两条示例转写真发一次请求，验证配置", "傳送兩筆範例辨識結果，驗證設定是否可用")}</small>{/if}
      </div>
      <button class="btn" disabled={busy} onclick={test}>{busy ? t("测试中…", "測試中…") : t("测试", "測試")}</button>
    </div>
  {/if}
</div>

<style>
  .selection { border-top: 1px solid var(--line); }
  .selection summary { cursor: pointer; padding: 14px 16px; font-weight: 600; }
  .selection summary span { margin-left: 8px; color: var(--fg3); font-size: 11.5px; font-weight: 400; }
  .selection .in { width: 180px; }
  .wait-input { display: flex; align-items: center; gap: 8px; flex: none; }
  .wait-input .in { width: 120px; }
  .selection-note { padding: 0 16px 14px; color: var(--fg3); font-size: 11.5px; line-height: 1.6; }
  .selection-note p { margin: 4px 0 10px; }
  .selection-note .err { color: var(--err); }
  .selection-footer { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .selection summary:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  .in { width: 280px; flex: none; border: 1px solid var(--line); background: var(--card2); border-radius: var(--rs); padding: 5px 10px; outline: none; -webkit-user-select: text; user-select: text; cursor: text; }
  .in:focus { border-color: var(--accent); }
  .in::placeholder { color: var(--fg3); }
  .row.col { flex-direction: column; align-items: stretch; gap: 6px; }
  .row.col small { color: var(--fg3); font-size: 11.5px; }
  .row.col small.err { color: var(--err); }
  .pair { display: flex; gap: 6px; align-items: center; }
  .pair .in { flex: 1; width: auto; min-width: 0; }
  .lbl small { word-break: break-all; -webkit-user-select: text; user-select: text; }
  .lbl small.err { color: var(--err); }
  .lbl small.ok { color: var(--ok); }
</style>
