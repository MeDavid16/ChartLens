<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "./lib/api";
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

  onMount(async () => {
    if (overlayIndex !== null) return;
    [settings, [disclaimer, caption]] = await Promise.all([api.getSettings(), api.disclaimer()]);
  });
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
    <History onopen={(r) => { result = r; loaded++; view = "main"; }} onclose={() => (view = "main")} />
  {:else if view === "compact"}
    <CompactView report={result?.report ?? null} onexpand={expand} />
  {:else}
    {#key loaded}
      <Main {settings} {disclaimer} {caption} bind:result onopen={open} />
    {/key}
  {/if}
{/if}
