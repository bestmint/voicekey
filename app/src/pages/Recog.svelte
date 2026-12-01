<script lang="ts">
  import { app, save } from "../lib/store.svelte";
  import { call, LOGIN, type Channel } from "../lib/api";
  import { t, channelInfo, localSize, uiMessage } from "../lib/i18n.svelte";
  import ChIcon from "../lib/ChIcon.svelte";
  import Account from "./Account.svelte";
  import Compare from "./Compare.svelte";
  import Jev from "./Jev.svelte";
  import Llm from "./Llm.svelte";

  const s = $derived(app.s!);
  const engines = $derived(app.info!.channels.filter((c) => c !== "all"));
  const loginChannels = $derived(
    s.channel === "all"
      ? engines.filter((c) => s.multi.includes(c) && LOGIN[c])
      : LOGIN[s.channel] ? [s.channel] : [],
  );
  const pick = (c: Channel) => save({ channel: c });
  const st = (c: Channel) => app.models[c] ?? { state: "missing" };
  const dl = (e: Event, c: Channel) => { e.stopPropagation(); call("model_download", { ch: c }); };
  // 保持渠道顺序；至少保留 2 个
  const toggle = (c: Channel) => {
    const on = s.multi.includes(c);
    if (on && s.multi.length <= 2) return;
    save({ channel: "all", multi: engines.filter((e) => (e === c ? !on : s.multi.includes(e))) });
  };
</script>

<h2>{t("识别渠道", "辨識服務")}</h2>
<div class="sub">{t("选择语音转文字的服务，随时可以在托盘菜单里切换。", "選擇語音轉文字的服務。你可以隨時從選單列切換。")}</div>
<div class="cards">
  {#each engines as c}
    {@const m = st(c)}
    {@const info = channelInfo(c)}
    {@const size = localSize(c)}
    <button class="ch" class:on={s.channel === c} onclick={() => pick(c)}>
      <div class="hd"><ChIcon ch={c} /><b>{info.name}</b><span class="radio"></span></div>
      <p>{info.desc}</p>
      <div class="tags">{#each info.tags as tag}<span class="pill">{tag}</span>{/each}</div>
      {#if size && (s.channel === c || m.state === "downloading" || m.state === "failed")}
        <div class="dl">
          {#if m.state === "ready"}<span class="ok">● {t("模型已就绪", "模型已就緒")}</span>
          {:else if m.state === "downloading"}
            模型 <span class="bar"><i style="width:{(m.progress ?? 0) * 100}%"></i></span>{Math.round((m.progress ?? 0) * 100)}%
          {:else if m.state === "failed"}
            <span class="err">{m.error ? uiMessage(m.error) : ""}</span>
            <span class="link" role="button" tabindex="-1" onclick={(e) => dl(e, c)} onkeydown={() => {}}>{t("重试", "重試")}</span>
          {:else}
            <span class="link" role="button" tabindex="-1" onclick={(e) => dl(e, c)} onkeydown={() => {}}>{t(`下载模型（${size}）`, `下載模型（${size}）`)}</span>
          {/if}
        </div>
      {/if}
      {#if LOGIN[c]}
        <div class="dl">{#if app.accounts[c]}<span class="ok">● {t("已登录", "已登入")}</span>{:else}{t("未登录", "未登入")}{/if}</div>
      {/if}
    </button>
  {/each}
  <button class="ch" class:wide={engines.length % 2 === 0} class:on={s.channel === "all"} onclick={() => pick("all")}>
    <div class="hd"><ChIcon ch="all" /><b>{channelInfo("all").name}</b><span class="radio"></span></div>
    <p>{channelInfo("all").desc}</p>
    <div class="multi">
      {#each engines as c}
        {@const on = s.multi.includes(c)}
        <span class="mc" class:on class:lock={on && s.multi.length <= 2} role="checkbox" aria-checked={on} tabindex="-1"
          title={on && s.multi.length <= 2 ? t("至少保留 2 个渠道", "至少保留 2 個辨識服務") : ""}
          onclick={(e) => { e.stopPropagation(); toggle(c); }} onkeydown={() => {}}>
          <span class="box"></span><ChIcon ch={c} size="xs" />{channelInfo(c).short}
        </span>
      {/each}
      <span class="cnt">{t(`已选 ${s.multi.length} 个`, `已選取 ${s.multi.length} 個`)}</span>
    </div>
  </button>
</div>
{#each loginChannels as ch (ch)}<Account {ch} />{/each}
{#if s.channel === "all"}<Llm /><Jev />{/if}
{#if !app.info!.offline.supported}
  <div class="note">ⓘ {t("豆包离线仅支持 Apple 芯片的 Mac，其他设备可使用微信离线。", "豆包離線僅支援搭載 Apple 晶片的 Mac。其他裝置可使用微信離線。")}</div>
{/if}
<h3>{t("渠道对比", "比較辨識服務")}</h3>
<Compare />

<style>
  .cards { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .ch { position: relative; display: flex; flex-direction: column; justify-content: flex-start; background: var(--card); border: 1.5px solid var(--line); border-radius: var(--r); padding: 14px; cursor: pointer; transition: 0.15s; text-align: left; }
  .ch:hover { border-color: color-mix(in srgb, var(--accent) 40%, var(--line)); }
  .ch.on { border-color: var(--accent); box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 18%, transparent); }
  .ch.wide { grid-column: span 2; }
  .hd { display: flex; align-items: center; gap: 10px; }
  .hd b { font-size: 13.5px; }
  p { color: var(--fg2); font-size: 12px; margin: 8px 0 10px; }
  .ch.wide p { margin-bottom: 0; }
  .tags { display: flex; gap: 5px; flex-wrap: wrap; }
  .radio { margin-left: auto; width: 16px; height: 16px; border-radius: 50%; border: 1.5px solid var(--fg3); }
  .on .radio { border: 5px solid var(--accent); }
  .dl { margin-top: 10px; display: flex; align-items: center; gap: 8px; font-size: 11.5px; color: var(--fg2); }
  .bar { flex: 1; height: 5px; border-radius: 3px; background: var(--line); overflow: hidden; }
  .bar i { display: block; height: 100%; background: var(--accent); border-radius: 3px; transition: width 0.3s; }
  .link { color: var(--accent); cursor: pointer; }
  .multi { margin-top: 10px; display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .mc { display: inline-flex; align-items: center; gap: 6px; padding: 4px 10px 4px 7px; border: 1px solid var(--line); border-radius: 999px; font-size: 12px; color: var(--fg2); background: var(--card); cursor: pointer; transition: 0.15s; }
  .mc:hover { border-color: color-mix(in srgb, var(--accent) 40%, var(--line)); }
  .mc.on { color: var(--fg); border-color: color-mix(in srgb, var(--accent) 55%, var(--line)); background: color-mix(in srgb, var(--accent) 8%, var(--card)); }
  .mc.lock { cursor: default; }
  .box { width: 13px; height: 13px; border-radius: 4px; border: 1.5px solid var(--fg3); position: relative; flex: none; }
  .mc.on .box { background: var(--accent); border-color: var(--accent); }
  .mc.on .box::after { content: ""; position: absolute; left: 3.5px; top: 0.5px; width: 3px; height: 7px; border: solid #fff; border-width: 0 1.6px 1.6px 0; transform: rotate(45deg); }
  .cnt { margin-left: auto; font-size: 11.5px; color: var(--fg3); }
  .err { flex: 1; color: var(--err); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
