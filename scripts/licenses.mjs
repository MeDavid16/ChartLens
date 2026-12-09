// Writes THIRD_PARTY_NOTICES.md from `cargo metadata` and the npm lockfile.
import { execSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const meta = JSON.parse(execSync("cargo metadata --format-version 1 --locked", { maxBuffer: 1 << 28 }).toString());
const ours = new Set(["chartlens-core", "chartlens-app"]);
const rust = meta.packages.filter((p) => !ours.has(p.name)).map((p) => [p.name, p.version, p.license ?? "see crate"]).sort();
const lock = JSON.parse(readFileSync("package-lock.json", "utf8"));
const npm = Object.entries(lock.packages).filter(([k, v]) => k.startsWith("node_modules/") && !v.dev)
  .map(([k, v]) => [k.replace(/^.*node_modules\//, ""), v.version, v.license ?? "see package"]).sort();
const table = (rows) => ["| Package | Version | License |", "|---|---|---|", ...rows.map((r) => `| ${r.join(" | ")} |`)].join("\n");
writeFileSync("THIRD_PARTY_NOTICES.md", `# Third-party notices

ChartLens AI is built with the open-source components below. Their licenses apply to those components.
Rust crates include build-time and platform-specific dependencies; not every crate ships in every build.

## JavaScript (runtime)

${table(npm)}

## Rust crates

${table(rust)}
`);
console.log(`Wrote ${npm.length} npm and ${rust.length} Rust entries.`);
