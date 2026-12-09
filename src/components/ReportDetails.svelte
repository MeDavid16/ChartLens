<script lang="ts">
  import type { Report } from "../lib/types";
  let { r }: { r: Report } = $props();
  const list = (xs: string[]) => xs.filter(Boolean);
</script>
<section class="details">
  <div class="summary">
    <h2>Summary {#if r.summary_by_ai}<span class="muted">(written by {r.provider}, checked for invented numbers)</span>{/if}</h2>
    <p>{r.summary}</p>
  </div>
  <div class="grid">
    <div><h2>Primary trend</h2><p>{r.primary_trend}</p></div>
    <div><h2>Momentum</h2><p>{r.momentum}</p></div>
    <div><h2>Volume</h2><p>{r.volume}</p></div>
  </div>
  {#if r.patterns.length}<div><h2>Detected patterns</h2><p>{r.patterns.map((p) => `${p.name} (${Math.round(p.clarity * 100)}% clarity)`).join(", ")}</p></div>{/if}
  {#if r.conflicts.length}<div><h2>Conflicting signals</h2><ul>{#each r.conflicts as c}<li>{c}</li>{/each}</ul></div>{/if}
  <details open>
    <summary>Scenarios</summary>
    <dl class="sc">
      <dt class="tone-bull">▲ Bull case</dt><dd>{r.scenarios.bull}</dd>
      <dt class="tone-mixed">◆ Base case</dt><dd>{r.scenarios.base}</dd>
      <dt class="tone-bear">▼ Bear case</dt><dd>{r.scenarios.bear}</dd>
    </dl>
  </details>
  {#if r.invalidation.length}<details open><summary>What would invalidate this read</summary><ul>{#each r.invalidation as t}<li>{t}</li>{/each}</ul></details>{/if}
  <details><summary>Limitations and missing information ({r.limitations.length})</summary><ul>{#each list(r.limitations) as t}<li>{t}</li>{/each}</ul></details>
  {#if r.integrity_notes.length}<details><summary>Data integrity notes ({r.integrity_notes.length})</summary><ul>{#each r.integrity_notes as t}<li>{t}</li>{/each}</ul></details>{/if}
  <details><summary>Score breakdown</summary>
    <table>
      <thead><tr><th>Category</th><th class="num">Subscore</th><th class="num">Evidence</th></tr></thead>
      <tbody>{#each r.score.categories as c}<tr class:off={c.support < 0.4}><td>{c.category.replace(/_/g, " ")}</td><td class="num">{c.support < 0.4 ? "Not scored" : Math.round(c.subscore)}</td><td class="num">{Math.round(c.support * 100)}%</td></tr>{/each}</tbody>
    </table>
    <p class="muted small">Categories without enough evidence are left out and the remaining weights are rescaled. Analysed {new Date(r.created_at).toLocaleString()} by {r.provider}.</p>
  </details>
</section>
<style>
  .details { display: flex; flex-direction: column; gap: 12px; }
  p { margin: 0; } .summary p { font-size: 15px; max-width: 80ch; }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 16px; }
  details > summary { cursor: pointer; font-weight: 600; color: var(--muted); font-size: 13px; }
  ul { margin: 6px 0 0 18px; padding: 0; }
  .sc { display: grid; grid-template-columns: max-content 1fr; gap: 6px 14px; margin: 8px 0 0; } .sc dd { margin: 0; }
  table { border-collapse: collapse; margin-top: 6px; font-size: 13px; } th, td { padding: 3px 10px 3px 0; text-align: left; } .num { text-align: right; }
  tr.off { color: var(--muted); } .small { font-size: 12px; margin-top: 6px; }
</style>
