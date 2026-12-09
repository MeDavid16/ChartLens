<script lang="ts">
  let { disclaimer, ondone }: { disclaimer: string; ondone: () => void } = $props();
  let agreed = $state(false);
</script>
<div class="wrap">
  <div class="card">
    <h1>Welcome to ChartLens AI</h1>
    <p>Capture any financial chart and get an evidence-based technical read: a score, a separate confidence rating, and the evidence behind both. Every number shows where it came from.</p>
    <h2>Set up free, private AI on this computer</h2>
    <ol>
      <li>Install Ollama from ollama.com (version 0.12.7 or later).</li>
      <li>In a terminal, run <code>ollama pull qwen3-vl:8b-instruct</code>. On the RTX 5090 desktop use <code>qwen3-vl:32b-instruct</code>.</li>
      <li>Open Settings, choose the preset for this computer, and press Test.</li>
    </ol>
    <p class="muted small">Laptops without a graphics card can use the desktop over your home network; see the AI setup guide. If no local AI answers, the chart is sent to Gemini's free tier, which may use it to improve Google's products. You can switch on local-only mode in Settings.</p>
    <h2>Before you start</h2>
    <p class="small disc">{disclaimer}</p>
    <label><input type="checkbox" bind:checked={agreed} /> I understand ChartLens AI is for education and information, not investment advice.</label>
    <button class="primary" disabled={!agreed} onclick={ondone}>Start using ChartLens AI</button>
  </div>
</div>
<style>
  .wrap { min-height: 100vh; display: grid; place-items: center; padding: 24px; }
  .card { max-width: 680px; background: var(--panel); border: 1px solid var(--rule); border-radius: var(--radius-m); padding: 24px 28px; }
  h1 { margin: 0 0 8px; font-size: 22px; } h2 { margin-top: 18px; }
  ol { padding-left: 20px; } li { margin: 4px 0; } code { background: var(--panel-2); padding: 1px 5px; border-radius: 3px; }
  .small { font-size: 12px; } .disc { color: var(--muted); }
  label { display: flex; gap: 8px; align-items: center; margin: 14px 0; }
</style>
