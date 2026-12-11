// Tauri doesn't have a Node.js server to do proper SSR
// so we use adapter-static with a fallback to index.html to put the site in SPA mode
// See: https://svelte.dev/docs/kit/single-page-apps
// See: https://v2.tauri.app/start/frontend/sveltekit/ for more info
import adapter from "@sveltejs/adapter-static";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

/** @type {import('@sveltejs/kit').Config} */
// The e2e run builds into folders of its own (E2E_BUILD), so it never rewrites the files a
// running `pnpm tauri dev` window is served from.
const e2e = process.env.E2E_BUILD === "1";

const config = {
  preprocess: vitePreprocess(),
  kit: {
    outDir: e2e ? ".svelte-kit-e2e" : ".svelte-kit",
    adapter: adapter({
      pages: e2e ? "build-e2e" : "build",
      assets: e2e ? "build-e2e" : "build",
      fallback: "index.html",
    }),
  },
};

export default config;
