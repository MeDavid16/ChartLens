import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
export default defineConfig({ root: __dirname, plugins: [svelte()], build: { outDir: "/tmp/preview-dist", emptyOutDir: true, assetsInlineLimit: 100000000 }, base: "./" });
