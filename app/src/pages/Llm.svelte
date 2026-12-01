<script lang="ts">
  import { app, save } from "../lib/store.svelte";
  import { call, type LlmConfig, type LlmTested, type PolishThinkingOverride, type PromptPreview } from "../lib/api";
  import { t, uiMessage } from "../lib/i18n.svelte";

  let { connectionOnly = false }: { connectionOnly?: boolean } = $props();
  let d = $state<LlmConfig>({ ...app.s!.llm });
  let busy = $state(false);
  let testResult = $state<{ ok: true; value: LlmTested } | { ok: false; error: string } | null>(null);
  let showPreview = $state(false);
  let preview = $state<PromptPreview | null>(null);
  let timeoutSec = $state<number>(Math.round(d.timeoutMs / 1000));
  let simPercent = $state<number>(Math.round(d.similarityThreshold * 100));
  let urlError = $state("");
  let polishDrafts = $state<Record<string, string>>({});
  let parameterError = $state<{ profileKey: string; draft: string; message: string } | null>(null);
  let savingParameters = $state(false);

  type PolishProfile = Pick<PolishThinkingOverride, "baseUrl" | "model">;
  const normalizeProfileUrl = (url: string) => url.trim().replace(/\/+$/, "");
  const samePolishProfile = (entry: PolishProfile, profile: PolishProfile) =>
    normalizeProfileUrl(entry.baseUrl) === profile.baseUrl && entry.model.trim() === profile.model;

  const polishProfile = $derived({ baseUrl: normalizeProfileUrl(d.baseUrl), model: d.model.trim() });
  const polishProfileKey = $derived(JSON.stringify([polishProfile.baseUrl, polishProfile.model]));
  const savedConnection = $derived(app.s!.llm);
  const polishOverrides = $derived(savedConnection.polishThinkingOverrides ?? []);
  const savedParameters = $derived(polishOverrides.find((entry) => samePolishProfile(entry, polishProfile))?.parameters ?? "");
  const polishParameters = $derived(polishDrafts[polishProfileKey] ?? savedParameters);
  const parametersDirty = $derived(polishParameters !== savedParameters);
  const currentParameterError = $derived(
    parameterError?.profileKey === polishProfileKey && parameterError.draft === polishParameters ? parameterError.message : "",
  );

  // 地址、Key、模型三项都填好之前视为未配置，后端同样不会发任何请求
  const missing = $derived(
    ([[t("地址", "網址"), d.baseUrl], ["API Key", d.apiKey], ["模型", d.model]] as const).filter(([, v]) => !v.trim()).map(([k]) => k),
  );
  const ready = $derived(missing.length === 0 && !urlError && (!connectionOnly
    || (samePolishProfile(savedConnection, polishProfile) && savedConnection.apiKey.trim() === d.apiKey.trim())));

  const commit = async () => {
    d.timeoutMs = Math.max(2, Math.min(30, Number.isFinite(timeoutSec) ? timeoutSec : 8)) * 1000;
    timeoutSec = Math.round(d.timeoutMs / 1000);
    d.similarityThreshold = Math.max(80, Math.min(100, simPercent)) / 100;
    urlError = "";
    let baseUrl = d.baseUrl;
    if (baseUrl.trim()) {
      try {
        await call<string>("llm_check_url", { baseUrl });
      } catch (e) {
        // 不合法的地址（如远程 http）不保存，其余改动照存
        urlError = String(e);
        baseUrl = app.s!.llm.baseUrl;
      }
    }
    const current = app.s!.llm;
    const llm = connectionOnly
      ? { ...current, baseUrl, apiKey: d.apiKey, model: d.model, timeoutMs: d.timeoutMs }
      : { ...d, baseUrl, polishThinkingOverrides: current.polishThinkingOverrides };
    save({ llm });
    if (showPreview) refreshPreview();
  };

  const toggleEnabled = () => {
    d.enabled = !d.enabled;
    testResult = null;
    commit();
  };

  async function refreshPreview() {
    try {
      preview = await call<PromptPreview>("llm_preview_prompt", { config: { ...d } });
    } catch {
      preview = null;
    }
  }

  function togglePreview() {
    showPreview = !showPreview;
    if (showPreview) refreshPreview();
  }

  function resetPrompt() {
    d.systemPrompt = "";
    commit();
  }

  function loadDefaultIntoEditor() {
    if (preview?.defaultSystem) {
      d.systemPrompt = preview.defaultSystem;
      commit();
    } else {
      refreshPreview().then(() => {
        if (preview?.defaultSystem) {
          d.systemPrompt = preview.defaultSystem;
          commit();
        }
      });
    }
  }

  function testedText({ text, ms, model, usage }: LlmTested) {
    const tokenUsage = usage ? ` · ${usage.totalTokens} tokens` : "";
    const timing = `（${ms}ms · ${model}${tokenUsage}）`;
    if (connectionOnly) return t(`整理结果\n${text}\n${timing}`, `整理結果\n${text}\n${timing}`);
    const details = `${text}${timing}`;
    return t(`定稿：${details}`, `定稿 · ${details}`);
  }

  async function validatePolishParameters(profileKey: string, draft: string) {
    parameterError = null;
    const parameters = draft.trim();
    try {
      await call<void>("text_polish_check_parameters", { parameters });
      return parameters && Object.keys(JSON.parse(parameters)).length ? parameters : "";
    } catch (error) {
      parameterError = { profileKey, draft, message: String(error) };
      return null;
    }
  }

  async function savePolishParameters() {
    const profile = polishProfile;
    const profileKey = polishProfileKey;
    const draft = polishParameters;
    savingParameters = true;
    try {
      const parameters = await validatePolishParameters(profileKey, draft);
      if (parameters === null) return;
      try {
        await call<string>("llm_check_url", { baseUrl: profile.baseUrl });
      } catch (error) {
        if (polishProfile.baseUrl === profile.baseUrl) urlError = String(error);
        return;
      }
      const current = app.s!.llm;
      const overrides = (current.polishThinkingOverrides ?? []).filter((entry) => !samePolishProfile(entry, profile));
      if (parameters) overrides.push({ ...profile, parameters });
      save({ llm: { ...current, polishThinkingOverrides: overrides } });
      if (polishDrafts[profileKey] === draft) delete polishDrafts[profileKey];
    } finally {
      savingParameters = false;
    }
  }

  async function testConn() {
    const config = connectionOnly ? { ...savedConnection } : { ...d };
    busy = true;
    testResult = null;
    try {
      const value = await call<LlmTested>(connectionOnly ? "text_polish_test" : "llm_test", { config });
      testResult = { ok: true, value };
    } catch (e) {
      testResult = { ok: false, error: String(e) };
    } finally {
      busy = false;
    }
  }
</script>

<h3>{connectionOnly ? t("文字模型连接", "文字模型連線") : t("LLM 融合定稿（OpenAI 兼容）", "LLM 整合定稿（相容於 OpenAI）")}</h3>
<div class="group">
  {#if !connectionOnly}
    <div class="row">
      <div class="lbl">
        {t("多渠道定稿后由 LLM 综合生成最终结果", "由 LLM 整合各服務的辨識結果")}
        <small>{t("对比各渠道识别文本，纠错并补全标点，在候选框顶部新增「最终定稿」行。识别文本会发送到你填写的地址。配置完成后由 LLM 代替 Jev 评选，Jev 设置保持不变，关闭 LLM 即恢复", "將辨識文字傳送到你指定的網址，由 LLM 比對文字、修正錯字並補上標點符號。「最終定稿」會出現在候選清單上方。完成設定後會使用 LLM 定稿，關閉此功能即可恢復原本的 Jev 選擇方式。")}</small>
      </div>
      <button class="sw" class:on={d.enabled} onclick={toggleEnabled} aria-label={t("启用 LLM 融合定稿", "啟用 LLM 整合定稿")}></button>
    </div>
  {/if}

  {#if connectionOnly || d.enabled}
    {#if missing.length}
      <div class="row"><small class="err">{t(`尚未配置，不会发送任何请求：还缺 ${missing.join("、")}`, `填完 ${missing.join("、")} 後才會傳送請求。`)}</small></div>
    {/if}
    <div class="row">
      <div class="lbl">
        Base URL
        <small>{t("OpenAI 兼容接口地址，自动补全 /chat/completions。远程须 https://，本机可用 http://localhost", "填入相容於 OpenAI 的 API 網址，系統會自動加上 /chat/completions。遠端服務須使用 https://，本機可使用 http://localhost。")}{#if connectionOnly} {t("连接设置与 LLM 融合定稿共用。", "連線設定與 LLM 整合定稿共用。")}{/if}</small>
      </div>
      <input
        class="in"
        type="text"
        spellcheck="false"
        aria-label="Base URL"
        placeholder={connectionOnly ? "http://localhost:11434/v1" : "https://…/v1"}
        bind:value={d.baseUrl}
        onblur={commit}
      />
    </div>
    {#if urlError}
      <div class="row"><small class="err">{uiMessage(urlError)}{t("（未保存）", "（未儲存）")}</small></div>
    {/if}
    <div class="row">
      <div class="lbl">
        API Key
        <small>{t("仅存本机；本地 Ollama / vLLM 不校验时填任意值", "只儲存在這部電腦。如果本機的 Ollama 或 vLLM 未驗證金鑰，可以填入任意值。")}</small>
      </div>
      <input
        class="in"
        type="password"
        autocomplete="off"
        spellcheck="false"
        aria-label="API Key"
        placeholder={connectionOnly ? "ollama" : "sk-..."}
        bind:value={d.apiKey}
        onblur={commit}
      />
    </div>
    <div class="row">
      <div class="lbl">
        模型
        <small>{t("填服务商提供的模型名", "填寫服務供應商提供的模型名稱")}</small>
      </div>
      <input
        class="in"
        type="text"
        spellcheck="false"
        aria-label={t("模型名", "模型名稱")}
        placeholder={connectionOnly ? "qwen3:4b-instruct" : t("模型名", "模型名稱")}
        bind:value={d.model}
        onblur={commit}
      />
    </div>
    {#if connectionOnly}
      <div class="row col">
        <div class="bar-hd">
          <div class="lbl">
            <label for="polish-thinking-parameters">{t("自定义思考参数", "自訂思考參數")}</label>
            <small id="polish-thinking-help">{t("为当前地址和模型指定 JSON 参数。留空或填写 {} 会自动选择思考参数。", "為目前的網址和模型指定 JSON 參數。留空或填入 {} 可自動選擇思考參數。")}</small>
          </div>
          <button type="button" class="btn smbtn" disabled={savingParameters || busy || !parametersDirty || !polishProfile.baseUrl || !polishProfile.model} onclick={savePolishParameters}>{savingParameters ? t("保存中…", "儲存中…") : t("保存参数", "儲存參數")}</button>
        </div>
        <textarea
          id="polish-thinking-parameters"
          class="ta"
          rows="3"
          spellcheck="false"
          placeholder={'{"reasoning_effort":"none"}'}
          value={polishParameters}
          oninput={(event) => {
            polishDrafts[polishProfileKey] = event.currentTarget.value;
            testResult = null;
          }}
          aria-invalid={!!currentParameterError}
          aria-describedby={currentParameterError ? "polish-thinking-help polish-thinking-error" : "polish-thinking-help"}
        ></textarea>
        {#if currentParameterError}
          <small class="err" id="polish-thinking-error" role="alert">{uiMessage(currentParameterError)}</small>
        {/if}
      </div>
    {/if}
    {#if !connectionOnly}
      <div class="row">
        <div class="lbl">
          {t("定稿后直接上屏", "定稿後直接輸入")}
          <small>{t("开启后融合完成自动上屏；关闭则停留在候选框顶部「最终定稿」行，按回车确认或按数字键选原始渠道", "開啟後，定稿會自動輸入。關閉時，可以按 Return 確認候選清單上方的「最終定稿」，或按數字鍵選取原始辨識結果。")}</small>
        </div>
        <button
          class="sw"
          class:on={d.autoInsert}
          onclick={() => {
            d.autoInsert = !d.autoInsert;
            commit();
          }}
          aria-label={t("定稿后直接上屏", "定稿後直接輸入")}
        ></button>
      </div>
      <div class="row">
        <div class="lbl">
          {t("流式输出（SSE）", "串流輸出（SSE）")}
          <small>{t("开启后在候选框「最终定稿」行边生成边显示", "開啟後，候選清單中的「最終定稿」會隨生成進度顯示。")}</small>
        </div>
        <button
          class="sw"
          class:on={d.stream}
          onclick={() => {
            d.stream = !d.stream;
            commit();
          }}
          aria-label={t("流式输出", "串流輸出")}
        ></button>
      </div>
    {/if}
    <div class="row">
      <div class="lbl">{t("请求超时", "請求逾時")}<small>{connectionOnly ? t("可设置 2 到 30 秒。超时后使用原文。", "可設定 2 到 30 秒。逾時後使用原文。") : t("2–30 秒，超时后保留原始渠道供手选", "可設定 2 到 30 秒，逾時後仍可手動選取原始辨識結果。")}</small></div>
      <div class="numbox">
        <input class="in sm" type="number" min="2" max="30" step="1" aria-label={t("请求超时（秒）", "請求逾時（秒）")} bind:value={timeoutSec} onblur={commit} />
        <span class="unit">秒</span>
      </div>
    </div>

    <!-- 省 Token：高相似度自动跳过 -->
    {#if !connectionOnly}
      <div class="row">
        <div class="lbl">
          {t("高相似度自动跳过 LLM（省 Token）", "相似度高時自動略過 LLM（節省 Token）")}
          <small>{t("当多个渠道定稿文本高度一致且未发生截断时，直接采用最优渠道，跳过 LLM 请求", "多個服務的結果高度相似且內容完整時，直接採用最佳辨識結果。")}</small>
        </div>
        <button
          class="sw"
          class:on={d.skipSimilar}
          onclick={() => {
            d.skipSimilar = !d.skipSimilar;
            commit();
          }}
          aria-label={t("高相似度自动跳过 LLM", "相似度高時自動略過 LLM")}
        ></button>
      </div>
      {#if d.skipSimilar}
        <div class="row">
          <div class="lbl">
            {t(`相似度阈值：${simPercent}%`, `相似度門檻 ${simPercent}%`)}
            <small>{t("越低越容易跳过省 Token，越高越严谨（推荐 92%）", "門檻越低，就越容易略過 LLM。門檻越高，結果就要越相似。建議設為 92%。")}</small>
          </div>
          <input
            class="rng"
            type="range"
            min="80"
            max="100"
            step="1"
            bind:value={simPercent}
            onchange={commit}
          />
        </div>
        <div class="row">
          <div class="lbl">{t("最少一致渠道数", "相似結果的最低筆數")}<small>{t("达到该路数且相似度达标时跳过（≥4 路时同时要求半数一致）", "達到指定數量及相似度門檻時會略過 LLM。有 4 個以上服務時，至少要有半數的結果相似。")}</small></div>
          <div class="segc">
            {#each [2, 3] as n}
              <button
                class:on={d.minAgreeChannels === n}
                onclick={() => {
                  d.minAgreeChannels = n;
                  commit();
                }}
              >{t(`${n} 路`, `${n} 筆`)}</button>
            {/each}
          </div>
        </div>
      {/if}

      <!-- 自定义 Prompt 与实时预览 -->
      <div class="row col">
        <div class="bar-hd">
          <div class="lbl">
            {t("自定义 System Prompt", "自訂系統提示詞（System Prompt）")}
            <small>{t("留空使用内置默认提示词", "留空會使用內建的預設提示詞")}</small>
          </div>
          <div class="acts">
            {#if !d.systemPrompt.trim()}
              <button class="linkbtn" onclick={loadDefaultIntoEditor}>{t("填入默认模板", "填入預設範本")}</button>
            {:else}
              <button class="linkbtn" onclick={resetPrompt}>{t("恢复默认", "恢復預設")}</button>
            {/if}
            <button class="btn smbtn" onclick={togglePreview}>{showPreview ? t("收起预览", "收合預覽") : t("预览最终 Prompt", "預覽提示詞")}</button>
          </div>
        </div>
        <textarea
          class="ta"
          rows="5"
          placeholder={t("留空则自动使用内置默认融合提示词……", "留空會使用內建的預設提示詞…")}
          bind:value={d.systemPrompt}
          onblur={commit}
        ></textarea>

        {#if showPreview}
          <div class="prev">
            <div class="bar-hd">
              <span class="mini">
                {t("实际发送预览", "傳送內容預覽")}{#if preview}（{uiMessage(preview.source)} · {t("约", "約")} {preview.estimatedTokens} tokens）{/if}
              </span>
              <div class="acts">
                <button class="linkbtn" onclick={refreshPreview}>{t("刷新", "重新整理")}</button>
              </div>
            </div>
            {#if preview}
              <div class="psec">
                <div class="plbl">SYSTEM</div>
                <pre>{preview.system}</pre>
              </div>
              <div class="psec">
                <div class="plbl">USER</div>
                <pre>{preview.user}</pre>
              </div>
            {/if}
          </div>
        {/if}
      </div>
    {/if}

    <!-- 连接测试 -->
    <div class="row">
      <div class="lbl">
        {t("连接测试", "連線測試")}
        {#if connectionOnly && parametersDirty}
          <small>{t("请先保存思考参数，再测试连接。", "請先儲存思考參數，再測試連線。")}</small>
        {:else if testResult}
          <small class:ok={testResult.ok} class:err={!testResult.ok} class:polish-preview={connectionOnly && testResult.ok}>{testResult.ok ? testedText(testResult.value) : uiMessage(testResult.error)}</small>
        {:else if !ready}
          <small class="err">{t("请先填好地址、API Key 和模型", "請先填寫網址、API Key 和模型")}</small>
        {:else}
          <small>{connectionOnly ? t("使用内置文本样例测试文字整理", "使用內建文字範例測試智慧文字整理") : t("用内置多渠道分歧示例实测一次 LLM 定稿", "用內建的辨識結果範例測試 LLM 定稿")}</small>
        {/if}
      </div>
      <button class="btn" disabled={busy || !ready || (connectionOnly && (parametersDirty || savingParameters))} onclick={testConn}>{busy ? t("测试中…", "測試中…") : t("测试连接", "測試連線")}</button>
    </div>
  {/if}
</div>

<style>
  .in { width: 220px; padding: 6px 10px; border: 1px solid var(--line); border-radius: 7px; background: var(--bg); color: var(--fg); font: inherit; font-size: 12.5px; }
  .in.sm { width: 68px; text-align: right; }
  .numbox { display: flex; align-items: center; gap: 6px; }
  .unit { font-size: 12px; color: var(--fg2); }
  .rng { width: 140px; accent-color: var(--accent); }
  .row.col { flex-direction: column; align-items: stretch; gap: 8px; }
  .bar-hd { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .acts { display: flex; align-items: center; gap: 10px; flex: none; }
  .mini { font-size: 11.5px; color: var(--fg2); font-weight: 500; }
  .linkbtn { border: 0; background: transparent; color: var(--accent); cursor: pointer; font: inherit; font-size: 12px; padding: 0; }
  .linkbtn:hover { text-decoration: underline; }
  .smbtn { padding: 4px 10px; font-size: 12px; }
  .ta {
    width: 100%; box-sizing: border-box; padding: 8px 10px; border: 1px solid var(--line); border-radius: 8px;
    background: var(--bg); color: var(--fg); font: inherit; font-size: 12px; line-height: 1.5; resize: vertical;
  }
  .prev { border: 1px solid var(--line); border-radius: 8px; background: var(--bg); padding: 10px; display: flex; flex-direction: column; gap: 8px; }
  .psec { display: flex; flex-direction: column; gap: 4px; }
  .plbl { font-size: 10.5px; font-weight: 600; color: var(--accent); letter-spacing: 0.05em; }
  .prev pre {
    margin: 0; white-space: pre-wrap; word-break: break-word; font-family: ui-monospace, SFMono-Regular, Consolas, monospace;
    font-size: 11.5px; line-height: 1.5; color: var(--fg2); max-height: 180px; overflow-y: auto;
    padding: 6px 8px; border-radius: 6px; background: var(--card); border: 1px solid var(--line);
  }
  .ok { color: var(--ok, #2ea043); }
  .polish-preview { white-space: pre-wrap; overflow-wrap: anywhere; }
  .err { color: var(--err); }
</style>
