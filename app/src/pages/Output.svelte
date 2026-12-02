<script lang="ts">
  import { app, save } from "../lib/store.svelte";
  import { t } from "../lib/i18n.svelte";
  import Llm from "./Llm.svelte";
  const s = $derived(app.s!);
  const all = $derived(s.channel === "all");
  const panelModes = $derived([
    ["remember", t("记住上次", "記住上次")],
    ["collapsed", t("默认收起", "預設收合")],
    ["expanded", t("默认展开", "預設展開")],
  ] as const);
  const sentenceEndingModes = $derived([
    ["keep", t("句末有标点", "句末有標點"), t("保留识别结果原有的句末标点。", "保留辨識結果原有的句末標點。")],
    ["remove", t("句末不加标点", "句末不加標點"), t("移除识别结果末尾的标点，保留中间的标点。", "移除辨識結果結尾的標點，保留中間的標點。")],
    ["auto", t("自动句末标点", "自動句末標點"), t("省略识别结果末尾的逗号和句号，保留问号、感叹号等其他标点。", "省略辨識結果末尾的逗號和句號，保留問號、驚嘆號等其他標點。")],
  ] as const);
  const sentenceEndingDescription = $derived(sentenceEndingModes.find(([mode]) => mode === s.sentenceEndingPunctuation)?.[2]);
</script>

<h2>{t("输出", "輸出")}</h2>
<div class="sub">{t("识别结果如何进入输入框。", "設定辨識結果的輸入方式。")}</div>
<div class="group">
  {#if app.info?.platform === "mac"}
    <div class="row">
      <div class="lbl">{t("中文输出", "中文輸出")}<small>{t("将语音识别结果转换为所选的中文。", "將語音辨識結果轉成所選的中文。")}</small></div>
      <div class="segc" role="group" aria-label={t("中文输出", "中文輸出")}>
        <button type="button" lang="zh-TW" class:on={s.chineseOutput === "traditional"} aria-pressed={s.chineseOutput === "traditional"} onclick={() => save({ chineseOutput: "traditional" })}>繁體中文</button>
        <button type="button" lang="zh-CN" class:on={s.chineseOutput === "simplified"} aria-pressed={s.chineseOutput === "simplified"} onclick={() => save({ chineseOutput: "simplified" })}>简体中文</button>
      </div>
    </div>
    {#if s.chineseOutput === "traditional"}
      <div class="row">
        <div class="lbl">{t("转换为台湾用语", "轉換為臺灣用語")}<small id="taiwan-terms-description">{t("关闭后保留原有输出，只转换为繁体字", "關閉後保留原有輸出，只轉換為繁體字")}</small></div>
        <button type="button" class="sw" class:on={s.useTaiwanTerms} role="switch" aria-checked={s.useTaiwanTerms} aria-label={t("转换为台湾用语", "轉換為臺灣用語")} aria-describedby="taiwan-terms-description" onclick={() => save({ useTaiwanTerms: !s.useTaiwanTerms })}></button>
      </div>
    {/if}
  {/if}
  <div class="row">
    <div class="lbl">{t("边说边上屏", "邊說邊輸入")}<small>{all ? t("「多渠道」模式下需先挑选结果，此项不可用", "多服務辨識需先選擇候選文字，因此無法使用這項功能") : t("识别中的文字实时打到光标处，结束后按定稿修正；关闭后改为结束时一次性粘贴", "辨識中的文字會即時輸入到游標位置，結束後依最終結果修正。關閉時，會在辨識結束後一次貼上文字。")}</small></div>
    <button class="sw" class:on={s.streaming} disabled={all} onclick={() => save({ streaming: !s.streaming })} aria-label={t("边说边上屏", "邊說邊輸入")}></button>
  </div>
  <div class="row">
    <div class="lbl">{t("胶囊显示实时文字", "浮窗顯示即時文字")}<small>{t("在屏幕底部胶囊中预览识别内容", "在螢幕底部的浮窗預覽辨識內容")}</small></div>
    <button class="sw" class:on={s.liveText} onclick={() => save({ liveText: !s.liveText })} aria-label={t("胶囊显示实时文字", "浮窗顯示即時文字")}></button>
  </div>
  <div class="row">
    <div class="lbl">{t("多渠道候选窗", "多服務辨識候選視窗")}<small>{s.pickPanelStart === "remember" ? t("首次展开，以后按最后一次手动收展的状态打开。", "初次使用時展開，之後沿用上次手動調整的狀態。") : s.pickPanelStart === "expanded" ? t("每次新录音先显示候选列表。", "每次開始錄音時，先顯示候選清單。") : t("每次新录音先显示小胶囊。", "每次開始錄音時，先顯示收合的浮窗。")} {t("录音中仍可随时切换，出结果待选择时自动展开。", "錄音中可隨時切換。有候選文字可選時，視窗會自動展開。")}</small></div>
    <div class="segc" role="group" aria-label={t("多渠道候选窗开始方式", "候選視窗初始顯示方式")}>
      {#each panelModes as [mode, label]}
        <button type="button" class:on={s.pickPanelStart === mode} aria-pressed={s.pickPanelStart === mode} onclick={() => save({ pickPanelStart: mode })}>{label}</button>
      {/each}
    </div>
  </div>
  {#if app.info?.platform === "mac"}
    <div class="row">
      <div class="lbl">
        {t("数字英文前后加空格", "數字英文前後加空格")}
        <small id="chinese-alphanumeric-spacing-description">{t("开启时在中文与英文或数字之间添加空格，关闭时移除这些空格。", "開啟時在中文與英文或數字之間加上空格，關閉時移除這些空格。")}</small>
      </div>
      <button type="button" class="sw" class:on={s.spaceBetweenChineseAndAlphanumerics} role="switch" aria-checked={s.spaceBetweenChineseAndAlphanumerics} aria-label={t("数字英文前后加空格", "數字英文前後加空格")} aria-describedby="chinese-alphanumeric-spacing-description" onclick={() => save({ spaceBetweenChineseAndAlphanumerics: !s.spaceBetweenChineseAndAlphanumerics })}></button>
    </div>
  {/if}
  <div class="row">
    <div class="lbl">{t("去除标点", "移除標點符號")}<small>{t("上屏前删掉逗号、句号等标点；小数点、千分位、时间和网址中的符号保留", "輸入前移除逗號、句號等標點，保留小數點、千分位符號，以及時間和網址裡的符號。")}</small></div>
    <button class="sw" class:on={s.stripPunctuation} onclick={() => save({ stripPunctuation: !s.stripPunctuation })} aria-label={t("去除标点", "移除標點符號")}></button>
  </div>
  {#if app.info?.platform === "mac"}
    <div class="row">
      <div class="lbl">
        {t("句末标点", "句末標點")}
        <small id="sentence-ending-description" aria-live="polite">{sentenceEndingDescription}</small>
      </div>
      <div class="segc" role="group" aria-label={t("句末标点", "句末標點")} aria-describedby="sentence-ending-description">
        {#each sentenceEndingModes as [mode, label]}
          <button type="button" class:on={s.sentenceEndingPunctuation === mode} aria-pressed={s.sentenceEndingPunctuation === mode} onclick={() => {
            if (s.sentenceEndingPunctuation !== mode) save({ sentenceEndingPunctuation: mode });
          }}>{label}</button>
        {/each}
      </div>
    </div>
  {/if}
  <div class="row">
    <div class="lbl">{t("无输入位置时也强制上屏", "找不到輸入位置時仍強制貼上")}<small>{t("开启后即使识别不到输入框也会直接粘贴，可能贴到错误位置，默认关闭", "開啟後，即使偵測不到輸入欄位也會直接貼上文字，可能貼到錯誤位置。預設關閉。")}</small></div>
    <button class="sw" class:on={s.forcePasteWithoutTarget} onclick={() => save({ forcePasteWithoutTarget: !s.forcePasteWithoutTarget })} aria-label={t("无输入位置时也强制上屏", "找不到輸入位置時仍強制貼上")}></button>
  </div>
  {#if app.info?.platform === "mac"}
    <div class="row">
      <div class="lbl">
        {t("智能文字整理", "智慧文字整理")}
        <small id="text-polish-description">{t("输入前用文字模型去除赘词、理顺语句和分段。多渠道模式会整理选中的结果。识别文字会发送到下方设置的地址，整理失败时保留原文。", "輸入前用文字模型刪除贅詞、理順語句和分段。多服務辨識會整理選取的結果。辨識文字會傳送到設定的網址，整理失敗時會保留原文。")}</small>
      </div>
      <button type="button" class="sw" class:on={s.textPolishEnabled} role="switch" aria-checked={s.textPolishEnabled} aria-label={t("智能文字整理", "智慧文字整理")} aria-describedby="text-polish-description" onclick={() => save({ textPolishEnabled: !s.textPolishEnabled })}></button>
    </div>
  {/if}
</div>
{#if app.info?.platform === "mac" && s.textPolishEnabled}
  <Llm connectionOnly />
{/if}
