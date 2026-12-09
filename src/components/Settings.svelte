<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorOf } from "../lib/api";
  import type { ProviderConfig, Settings } from "../lib/types";
  let { settings, disclaimer, onclose }: { settings: Settings; disclaimer: string; onclose: (s: Settings) => void } = $props();
  // svelte-ignore state_referenced_locally
  let s: Settings = $state(structuredClone($state.snapshot(settings)));
  let presets: [string, ProviderConfig][] = $state([]);
  let keyInput: Record<string, string> = $state({});
  let hasKey: Record<string, boolean> = $state({});
  let test: Record<string, string> = $state({});
  let spent = $state(0);
  let saved = $state("");
  let host = $state("");

  onMount(async () => {
    presets = await api.presets();
    spent = await api.spentToday();
    for (const p of s.providers) hasKey[p.id] = await api.hasSecret(`provider:${p.id}`);
  });
  function move(i: number, d: number) {
    const j = i + d; if (j < 0 || j >= s.providers.length) return;
    [s.providers[i], s.providers[j]] = [s.providers[j], s.providers[i]];
  }
  function applyPreset(name: string) {
    const p = presets.find(([n]) => n === name)?.[1]; if (!p) return;
    const i = s.providers.findIndex((x) => x.kind === "local");
    const next = { ...p, endpoint: p.endpoint.replace("<host>", host.trim() || "<host>") };
    if (i >= 0) s.providers[i] = next; else s.providers.unshift(next);
  }
  async function saveKey(p: ProviderConfig) {
    await api.setSecret(`provider:${p.id}`, keyInput[p.id] ?? "");
    hasKey[p.id] = !!(keyInput[p.id] ?? "").trim(); keyInput[p.id] = "";
  }
  async function runTest(p: ProviderConfig) {
    test[p.id] = "Testing…";
    try { await api.saveSettings($state.snapshot(s)); test[p.id] = await api.testProvider(p.id); }
    catch (e) { test[p.id] = errorOf(e).message; }
  }
  async function save() {
    try { await api.saveSettings($state.snapshot(s)); saved = "Settings saved"; onclose($state.snapshot(s)); }
    catch (e) { saved = errorOf(e).message; }
  }
  async function wipe() {
    if (confirm("Delete every saved analysis and screenshot? This cannot be undone.")) { await api.historyDeleteAll(); saved = "History deleted"; }
  }
</script>

<div class="page">
  <header><h1>Settings</h1><div class="grow"></div><span class="muted">{saved}</span><button onclick={() => onclose(settings)}>Cancel</button><button class="primary" onclick={save}>Save settings</button></header>

  <section>
    <h2>AI providers, tried in this order</h2>
    <p class="muted">The first provider that answers is used. Local models are free and private. If none of the free providers answer, paid providers are only used within your daily limit.</p>
    <div class="preset">
      <label>Quick setup for this computer
        <select onchange={(e) => applyPreset((e.currentTarget as HTMLSelectElement).value)}>
          <option value="">Choose a preset…</option>{#each presets as [n]}<option value={n}>{n}</option>{/each}
        </select>
      </label>
      <label>Desktop name or IP (for the network preset)<input bind:value={host} placeholder="e.g. 192.168.1.20" /></label>
    </div>
    {#each s.providers as p, i (p.id + i)}
      <div class="prov" class:off={!p.enabled}>
        <div class="row">
          <label class="en"><input type="checkbox" bind:checked={p.enabled} /> <strong>{p.label}</strong></label>
          <span class="muted">{p.kind === "local" ? "Free · private" : p.paid ? "Paid" : "Free tier · cloud"}</span>
          <div class="grow"></div>
          <button onclick={() => move(i, -1)} disabled={i === 0} aria-label="Move up">↑</button>
          <button onclick={() => move(i, 1)} disabled={i === s.providers.length - 1} aria-label="Move down">↓</button>
          <button onclick={() => runTest(p)}>Test</button>
        </div>
        <div class="row fields">
          <label>Endpoint<input bind:value={p.endpoint} /></label>
          <label>Model<input bind:value={p.model} /></label>
          {#if p.kind !== "local"}
            <label>API key<input type="password" placeholder={hasKey[p.id] ? "Key saved ✓ (type to replace)" : "Paste key"} bind:value={keyInput[p.id]} autocomplete="off" /></label>
            <button onclick={() => saveKey(p)}>Save key</button>
          {/if}
          {#if p.paid}
            <label class="price">$ / M input<input type="number" min="0" step="0.01" bind:value={p.usd_per_mtok_in} /></label>
            <label class="price">$ / M output<input type="number" min="0" step="0.01" bind:value={p.usd_per_mtok_out} /></label>
          {/if}
        </div>
        {#if test[p.id]}<p class="test">{test[p.id]}</p>{/if}
      </div>
    {/each}
  </section>

  <section class="grid">
    <div>
      <h2>Privacy and cost</h2>
      <label class="en"><input type="checkbox" bind:checked={s.local_only} /> Local only: never send charts to cloud AI</label>
      <p class="muted small">Cloud providers receive the chart image. Gemini's free tier may use it to improve Google's products.</p>
      <label>Daily limit for paid AI (USD)<input type="number" min="0" step="0.5" bind:value={s.daily_cap_usd} /></label>
      <p class="muted small">Spent today: ${spent.toFixed(2)}. At $0 the app asks before any paid call.</p>
    </div>
    <div>
      <h2>Capture and display</h2>
      <label>Capture hotkey<input bind:value={s.hotkey} /></label>
      <p class="muted small">Format: CommandOrControl+Shift+C. CommandOrControl means Ctrl on Windows and Cmd on Mac.</p>
      <label>Default analysis<select bind:value={s.mode}><option value="quick">Quick scan</option><option value="professional">Professional</option><option value="deep">Deep research</option></select></label>
      <label>Theme<select bind:value={s.theme}><option value="dark">Dark</option><option value="light">Light</option></select></label>
      <label class="en"><input type="checkbox" bind:checked={s.compact_on_top} /> Keep compact view on top of other windows</label>
    </div>
    <div>
      <h2>History</h2>
      <label class="en"><input type="checkbox" bind:checked={s.keep_history} /> Save analyses and screenshots on this computer</label>
      <button class="danger" onclick={wipe}>Delete all history</button>
    </div>
  </section>

  <section><h2>Disclaimer</h2><p class="muted small disc">{disclaimer}</p></section>
</div>

<style>
  .page { height: 100vh; overflow: auto; padding: 16px 20px; display: flex; flex-direction: column; gap: 18px; }
  header { display: flex; align-items: center; gap: 8px; position: sticky; top: -16px; background: var(--bg); padding: 8px 0; z-index: 1; }
  h1 { font-size: 20px; margin: 0; } .grow { flex: 1; }
  section { background: var(--panel); border: 1px solid var(--rule); border-radius: var(--radius-m); padding: 14px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 20px; }
  label { display: flex; flex-direction: column; gap: 3px; font-size: 13px; color: var(--muted); margin-bottom: 8px; }
  label.en { flex-direction: row; align-items: center; gap: 6px; color: var(--ink); }
  .preset { display: flex; gap: 16px; flex-wrap: wrap; } .preset label { min-width: 260px; }
  .prov { border-top: 1px solid var(--rule); padding: 10px 0; } .prov.off { opacity: .6; }
  .row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; } .fields label { flex: 1; min-width: 180px; margin: 6px 0 0; }
  .fields button { align-self: flex-end; } .price { max-width: 120px; min-width: 0 !important; }
  .test { margin: 6px 0 0; font-size: 13px; } .small { font-size: 12px; } .disc { max-width: 110ch; }
  .danger { border-color: var(--bear); color: var(--bear); }
</style>
