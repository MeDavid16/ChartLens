<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorOf, onProgress, readFileAsDataUrl } from "../lib/api";
  import type { AnalyzeResult, Mode, Settings, Stage } from "../lib/types";
  import ChartView from "../components/ChartView.svelte";
  import ScoreRuler from "../components/ScoreRuler.svelte";
  import ConfidenceBadge from "../components/ConfidenceBadge.svelte";
  import EvidenceList from "../components/EvidenceList.svelte";
  import LevelsTable from "../components/LevelsTable.svelte";
  import ReportDetails from "../components/ReportDetails.svelte";
  import Disclaimer from "../components/Disclaimer.svelte";
  import { formatPrice } from "../lib/format";

  let { settings, disclaimer, caption, result = $bindable(), incoming, onopen }:
    { settings: Settings; disclaimer: string; caption: string; result: AnalyzeResult | null;
      incoming: { image: string; n: number } | null; onopen: (v: "settings" | "history" | "compact") => void } = $props();

  // svelte-ignore state_referenced_locally
  let image: string | null = $state(result?.image ?? null);
  let ticker = $state("");
  // svelte-ignore state_referenced_locally
  let mode: Mode = $state(settings.mode);
  let busy = $state(false);
  let stage: Stage | null = $state(null);
  let error: string | null = $state(null);
  let consent: { message: string; est: number } | null = $state(null);
  let fileInput: HTMLInputElement;
  const stageText: Record<Stage, string> = { preparing: "Preparing image", reading: "Reading the chart", scoring: "Scoring", writing: "Writing summary", done: "Done" };
  let report = $derived(result?.report ?? null);
  let cloudNotice = $derived(!settings.local_only && settings.providers.some((p) => p.enabled && p.kind !== "local"));

  function setImage(src: string, auto = true) { image = src; result = null; error = null; if (auto) analyze(); }

  async function analyze(allowUsd: number | null = null) {
    if (!image || busy) return;
    busy = true; error = null; consent = null; stage = "preparing";
    try {
      result = await api.analyze(image, mode, ticker.trim() || null, allowUsd);
      image = result.image;
    } catch (e) {
      const err = errorOf(e);
      if (err.kind === "needs_consent") consent = { message: err.message, est: err.est_usd };
      else error = err.message;
    } finally { busy = false; stage = null; }
  }

  async function paste() {
    error = null;
    const img = await api.readClipboardImage().catch(() => null);
    if (img) setImage(img); else error = "The clipboard doesn't contain an image. Copy a chart screenshot first.";
  }
  async function useFile(f: File | undefined) {
    if (!f) return;
    if (!/^image\/(png|jpeg|webp)$/.test(f.type)) { error = "Use a PNG, JPEG or WebP image."; return; }
    setImage(await readFileAsDataUrl(f));
  }

  // Captures arrive at the App level (so the hotkey works from any view) and are handed in here.
  let seen = 0;
  $effect(() => { if (incoming && incoming.n !== seen) { seen = incoming.n; setImage(incoming.image); } });

  onMount(() => {
    const offs = [onProgress((s) => (stage = s))];
    const onPaste = (e: ClipboardEvent) => {
      if ((e.target as HTMLElement)?.tagName === "INPUT") return;
      const f = [...(e.clipboardData?.files ?? [])].find((x) => x.type.startsWith("image/"));
      if (f) { e.preventDefault(); useFile(f); }
    };
    window.addEventListener("paste", onPaste);
    return () => { window.removeEventListener("paste", onPaste); offs.forEach((p) => p.then((f) => f())); };
  });
</script>

<div class="app">
  <header class="bar">
    <div class="group">
      <button class="primary" onclick={() => api.startCapture().catch((e) => (error = errorOf(e).message))} title="Capture ({settings.hotkey})">Capture chart</button>
      <button onclick={paste}>Paste</button>
      <button onclick={() => fileInput.click()}>Open file</button>
      <input bind:this={fileInput} type="file" accept="image/png,image/jpeg,image/webp" hidden onchange={(e) => useFile((e.currentTarget as HTMLInputElement).files?.[0])} />
    </div>
    <div class="group">
      <input class="ticker" placeholder="Ticker (optional)" bind:value={ticker} aria-label="Ticker" maxlength="12" onkeydown={(e) => e.key === "Enter" && analyze()} />
      <select bind:value={mode} aria-label="Analysis mode">
        <option value="quick">Quick scan</option><option value="professional">Professional</option><option value="deep">Deep research</option>
      </select>
      <button onclick={() => analyze()} disabled={!image || busy}>{busy ? "Analysing…" : "Analyze"}</button>
    </div>
    <div class="group end">
      <button onclick={() => onopen("history")}>History</button>
      <button onclick={() => onopen("settings")}>Settings</button>
      <button onclick={() => onopen("compact")} title="Small always-on-top view">Compact</button>
    </div>
  </header>

  {#if busy && stage}<div class="progress" role="status"><span class="spinner" aria-hidden="true"></span>{stageText[stage]}…</div>{/if}
  {#if error}<div class="alert" role="alert">{error}</div>{/if}
  {#if consent}
    <div class="alert consent" role="alertdialog" aria-label="Paid AI">
      <span>{consent.message} Use it for this chart?</span>
      <button class="primary" onclick={() => analyze(consent!.est * 1.5)}>Use it once</button>
      <button onclick={() => (consent = null)}>Cancel</button>
    </div>
  {/if}

  <main class="body">
    <section class="left">
      <ChartView {image} {report} ondropfile={useFile} />
    </section>
    <aside class="right">
      {#if report}
        <div class="meta muted">
          {report.ticker ? report.ticker.value : "Ticker unknown"}
          {#if report.timeframe} · {report.timeframe.value}{/if}
          {#if report.price_shown} · shown {formatPrice(report.price_shown.value, report.price_shown.provenance)}{/if}
        </div>
        <ScoreRuler score={report.score.score} classification={report.score.classification} {caption} />
        <ConfidenceBadge c={report.confidence} />
        <div class="ev">
          <EvidenceList title="Bullish evidence" items={report.bullish} tone="bull" />
          <EvidenceList title="Bearish evidence" items={report.bearish} tone="bear" />
        </div>
        <LevelsTable r={report} />
      {:else}
        <p class="muted">The score, evidence and levels appear here after analysis.</p>
        {#if cloudNotice}<p class="muted small">If your local AI is unavailable, the chart image is sent to a cloud provider (Gemini's free tier may use it to improve Google's products). Turn on local-only in Settings to prevent this.</p>{/if}
      {/if}
    </aside>
    {#if report}
      <section class="bottom">
        <ReportDetails r={report} />
        <Disclaimer text={disclaimer} />
      </section>
    {/if}
  </main>
</div>

<style>
  .app { display: flex; flex-direction: column; height: 100vh; }
  .bar { display: flex; flex-wrap: wrap; gap: 12px; align-items: center; padding: 10px 14px; border-bottom: 1px solid var(--rule); background: var(--panel); }
  .group { display: flex; gap: 6px; align-items: center; } .end { margin-left: auto; }
  .ticker { width: 150px; text-transform: uppercase; } .ticker::placeholder { text-transform: none; }
  .progress, .alert { margin: 8px 14px 0; padding: 8px 12px; border-radius: var(--radius-s); display: flex; gap: 10px; align-items: center; }
  .progress { background: var(--panel-2); }
  .alert { background: var(--bear-bg); border: 1px solid var(--bear); }
  .consent { background: var(--mixed-bg); border-color: var(--mixed); } .consent span { flex: 1; }
  .spinner { width: 12px; height: 12px; border: 2px solid var(--rule); border-top-color: var(--signal); border-radius: 50%; animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .body { flex: 1; overflow: auto; display: grid; grid-template-columns: minmax(0, 1.6fr) minmax(320px, 1fr); grid-template-rows: minmax(360px, 62vh) auto; gap: 16px; padding: 14px; }
  .left { min-height: 0; } .right { display: flex; flex-direction: column; gap: 16px; overflow: auto; background: var(--panel); border: 1px solid var(--rule); border-radius: var(--radius-m); padding: 14px; }
  .bottom { grid-column: 1 / -1; background: var(--panel); border: 1px solid var(--rule); border-radius: var(--radius-m); padding: 14px; }
  .meta { font-size: 13px; } .ev { display: flex; flex-direction: column; gap: 12px; } .small { font-size: 12px; }
  @media (max-width: 900px) { .body { grid-template-columns: 1fr; grid-template-rows: auto; } }
</style>
