<script lang="ts">
  import { classificationStyle } from "../lib/format";
  import { api } from "../lib/api";
  import type { Report } from "../lib/types";
  let { report, busy, error, onexpand }: { report: Report | null; busy: boolean; error: string; onexpand: () => void } = $props();
  let st = $derived(report ? classificationStyle(report.score.classification) : null);
</script>
<div class="compact">
  {#if busy}<p class="muted" role="status">Analysing…</p>{/if}
  {#if error}<p class="tone-bear" role="alert">{error}</p>{/if}
  {#if report && st}
    <div class="top tone-{st.tone}"><span aria-hidden="true">{st.icon}</span><strong>{st.label}</strong>{#if report.score.score !== null}<span class="num">{report.score.score}</span>{/if}</div>
    <div class="muted">{report.ticker?.value ?? "Ticker unknown"} · {report.confidence.level} confidence</div>
    {#if report.bullish[0]}<div class="line"><span class="tone-bull">▲</span> {report.bullish[0].text}</div>{/if}
    {#if report.bearish[0]}<div class="line"><span class="tone-bear">▼</span> {report.bearish[0].text}</div>{/if}
    {#if report.invalidation[0]}<div class="line muted">Risk: {report.invalidation[0]}</div>{/if}
  {:else}<p class="muted">No analysis yet.</p>{/if}
  <div class="actions"><button class="primary" onclick={() => api.startCapture()}>Capture</button><button onclick={onexpand}>Full view</button></div>
</div>
<style>
  .compact { padding: 12px 14px; display: flex; flex-direction: column; gap: 6px; height: 100vh; }
  .top { display: flex; gap: 8px; align-items: baseline; font-size: 17px; } .num { margin-left: auto; font-size: 26px; font-weight: 700; }
  .line { font-size: 13px; } .actions { margin-top: auto; display: flex; gap: 6px; }
</style>
