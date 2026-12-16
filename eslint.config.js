import js from "@eslint/js";
import { defineConfig } from "eslint/config";
import svelte from "eslint-plugin-svelte";
import globals from "globals";
import ts from "typescript-eslint";
import svelteConfig from "./svelte.config.js";

// Only src/lib/ui/ may touch the vendor UI library. See docs/architecture/ui-layer.md.
const vendorImportBan = {
	patterns: [
		{
			group: ["bits-ui", "bits-ui/*"],
			message: "Import UI components from $lib/ui, not bits-ui (docs/architecture/ui-layer.md).",
		},
		{
			group: ["$lib/ui/vendor", "$lib/ui/vendor/*", "**/ui/vendor", "**/ui/vendor/*"],
			message: "Import UI components from $lib/ui, not its vendor folder (docs/architecture/ui-layer.md).",
		},
	],
};

// Only src/lib/api/ may talk to Tauri, so the screens can later run on a server's HTTP API.
// See docs/architecture/platforms.md (decision 0031).
const tauriImportBan = {
	patterns: [
		{
			group: ["@tauri-apps/*"],
			message: "Call the core through $lib/api, not Tauri directly (docs/architecture/platforms.md).",
		},
	],
};

export default defineConfig(
	{
		ignores: [
			"build/",
			".worktrees/",
			"tools/flow/",
			".svelte-kit/",
			"build-e2e/",
			".svelte-kit-e2e/",
			"node_modules/",
			"src-tauri/",
			"src/lib/ui/vendor/",
			"src/lib/api/bindings.ts",
		],
	},
	js.configs.recommended,
	...ts.configs.recommended,
	...svelte.configs.recommended,
	{ languageOptions: { globals: { ...globals.browser, ...globals.node } } },
	{
		files: ["**/*.svelte", "**/*.svelte.ts", "**/*.svelte.js"],
		languageOptions: {
			parserOptions: { parser: ts.parser, extraFileExtensions: [".svelte"], svelteConfig },
		},
	},
	{
		files: ["src/**/*.{ts,js,svelte}"],
		ignores: ["src/lib/ui/**", "src/lib/api/**"],
		rules: {
			"no-restricted-imports": [
				"error",
				{ patterns: [...vendorImportBan.patterns, ...tauriImportBan.patterns] },
			],
		},
	},
	{
		files: ["src/lib/ui/**/*.{ts,js,svelte}"],
		ignores: ["src/lib/ui/vendor/**"],
		rules: { "no-restricted-imports": ["error", tauriImportBan] },
	},
	{
		files: ["src/lib/api/**/*.{ts,js,svelte}"],
		rules: { "no-restricted-imports": ["error", vendorImportBan] },
	},
);
