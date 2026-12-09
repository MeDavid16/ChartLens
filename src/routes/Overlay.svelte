<script lang="ts">
  // One per monitor: the frozen screen, dimmed, with a clear box where the user drags.
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { MIN_DRAG, normaliseDrag } from "../lib/selection";
  let { index }: { index: number } = $props();
  let src = $state<string | null>(null);
  type Pt = { x: number; y: number };
  let start = $state<Pt | null>(null);
  let cur = $state<Pt | null>(null);
  let box = $derived(start && cur ? normaliseDrag(start.x, start.y, cur.x, cur.y) : null);
  let dpr = $state(window.devicePixelRatio || 1);

  onMount(() => {
    document.documentElement.style.overflow = "hidden";
    document.body.style.overflow = "hidden";
    api.overlayImage(index).then((s) => (src = s)).catch(() => api.cancelCapture());
    const key = (e: KeyboardEvent) => { if (e.key === "Escape") api.cancelCapture(); };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });
  function down(e: PointerEvent) { if (e.button !== 0) { api.cancelCapture(); return; } start = { x: e.clientX, y: e.clientY }; cur = start; (e.target as Element).setPointerCapture(e.pointerId); }
  function move(e: PointerEvent) { if (start) cur = { x: e.clientX, y: e.clientY }; }
  function up() {
    const b = box; start = null; cur = null;
    if (b && b.w >= MIN_DRAG && b.h >= MIN_DRAG) api.finishCapture(index, b.x, b.y, b.w, b.h);
  }
</script>

<div class="ov" role="application" aria-label="Drag to select a chart. Escape cancels." onpointerdown={down} onpointermove={move} onpointerup={up}>
  {#if src}<img {src} alt="" draggable="false" />{/if}
  <svg width="100%" height="100%" aria-hidden="true">
    <defs><mask id="m"><rect width="100%" height="100%" fill="white" />{#if box}<rect x={box.x} y={box.y} width={box.w} height={box.h} fill="black" />{/if}</mask></defs>
    <rect width="100%" height="100%" fill="rgba(8,12,20,0.45)" mask="url(#m)" />
    {#if box}<rect x={box.x} y={box.y} width={box.w} height={box.h} fill="none" stroke="#6ea8fe" stroke-width="1.5" />{/if}
  </svg>
  {#if box}<div class="size" style="left:{box.x}px;top:{Math.max(0, box.y - 26)}px">{Math.round(box.w * dpr)} × {Math.round(box.h * dpr)}</div>
  {:else}<div class="hint">Drag around the chart · Esc to cancel</div>{/if}
</div>

<style>
  .ov { position: fixed; inset: 0; cursor: crosshair; user-select: none; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; }
  svg { position: absolute; inset: 0; }
  .size, .hint { position: absolute; font: 12px var(--font); color: #fff; background: rgba(8,12,20,.8); padding: 3px 8px; border-radius: 4px; }
  .hint { top: 16px; left: 50%; transform: translateX(-50%); }
</style>
