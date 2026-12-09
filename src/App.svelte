<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorOf, onImageReady } from "./lib/api";
  import type { AnalyzeResult, Settings as S } from "./lib/types";
  import Main from "./routes/Main.svelte";
  import Overlay from "./routes/Overlay.svelte";
  import Settings from "./components/Settings.svelte";
  import History from "./components/History.svelte";
  import CompactView from "./components/CompactView.svelte";
  import FirstLaunch from "./components/FirstLaunch.svelte";

  const hash = location.hash;
  const overlayIndex = hash.startsWith("#/overlay") ? Number(new URLSearchParams(hash.split("?")[1]).get("i") ?? 0) : null;

  let settings: S | null = $state(null);
  let disclaimer = $state("");
  let caption = $state("");
  let view: "main" | "settings" | "history" | "compact" = $state("main");
  let result: AnalyzeResult | null = $state(null);
  let loaded = $state(0); // bumped when a history item is opened, to reset the main view
  let incoming: { image: string; n: number } | null = $state(null);
  let compactBusy = $state(false);
  let compactError = $state("");

  onMount(() => {
    if (overlayIndex !== null) return;
    Promise.all([api.getSettings(), api.disclaimer()]).then(([s, [d, c]]) => { settings = s; disclaimer = d; caption = c; });
    // Listen here, not in Main, so a capture started from any view is never lost.
    const off = onImageReady(onCapture);
    return () => { off.then((f) => f()); };
  });

  async function onCapture(image: string) {
    if (view === "compact" && settings) {
      compactBusy = true; compactError = "";
      try { result = await api.analyze(image, settings.mode, null); }
      catch (e) {
        const err = errorOf(e);
        if (err.kind === "needs_consent") { await expand(); incoming = { image, n: (incoming?.n ?? 0) + 1 }; }
        else compactError = err.message;
      } finally { compactBusy = false; }
      return;
    }
    view = "main";
    incoming = { image, n: (incoming?.n ?? 0) + 1 };
  }
  $effect(() => { document.documentElement.dataset.theme = settings?.theme ?? "dark"; });

  async function open(v: "settings" | "history" | "compact") {
    if (v === "compact") await api.setCompact(true);
    view = v;
  }
  async function expand() { await api.setCompact(false); view = "main"; }
  async function finishFirstLaunch() {
    if (!settings) return;
    settings.first_launch_done = true;
    await api.saveSettings($state.snapshot(settings));
  }
</script>

{#if overlayIndex !== null}
  <Overlay index={overlayIndex} />
{:else if settings}
  {#if !settings.first_launch_done}
    <FirstLaunch {disclaimer} ondone={finishFirstLaunch} />
  {:else if view === "settings"}
    <Settings {settings} {disclaimer} onclose={(s) => { settings = s; view = "main"; }} />
  {:else if view === "history"}
    <History onopen={(r) => { result = r; incoming = null; loaded++; view = "main"; }} onclose={() => (view = "main")} />
  {:else if view === "compact"}
    <CompactView report={result?.report ?? null} busy={compactBusy} error={compactError} onexpand={expand} />
  {:else}
    {#key loaded}
      <Main {settings} {disclaimer} {caption} bind:result {incoming} onopen={open} />
    {/key}
  {/if}
{/if}
