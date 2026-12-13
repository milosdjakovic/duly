// Hard rule: no ellipsis ("…" or "...") in any text the app shows. Labels, placeholders, titles,
// menu items and status lines all read as finished words (AGENTS.md, Hard rules).
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const ROOT = join(__dirname, "..");

function files(dir: string): string[] {
	return readdirSync(dir).flatMap((name) => {
		const path = join(dir, name);
		if (statSync(path).isDirectory()) return name === "vendor" ? [] : files(path);
		return /\.(svelte|ts)$/.test(name) && !/\.test\.ts$/.test(name) && name !== "bindings.ts"
			? [path]
			: [];
	});
}

/** The source without comments, so a note to developers may still say "…". */
function shown(source: string): string {
	return source
		.replace(/<!--[\s\S]*?-->/g, "")
		.replace(/\/\*[\s\S]*?\*\//g, "")
		.replace(/(^|[^:"'`])\/\/.*$/gm, "$1");
}

describe("UI text", () => {
	it("has no ellipsis anywhere", () => {
		const found = files(ROOT).flatMap((path) =>
			shown(readFileSync(path, "utf8"))
				.split("\n")
				// `...` followed by a quote or tag is text; `{...rest}` is a spread.
				.filter((line) => line.includes("…") || /\.\.\.\s*["'`<]/.test(line))
				.map((line) => `${path.slice(ROOT.length + 1)}: ${line.trim()}`),
		);
		expect(found).toEqual([]);
	});

	// CSS draws "…" too: `truncate`, `text-ellipsis` and `line-clamp` cut text with one. Long text
	// wraps, or is cut at the edge with `clip-end` / `clip-lines-2` (app.css).
	it("isn't cut off with an ellipsis by CSS", () => {
		const found = files(ROOT).flatMap((path) =>
			shown(readFileSync(path, "utf8"))
				.split("\n")
				.filter((line) => /(^|[\s"'`:])(truncate|text-ellipsis|line-clamp-\d+)(?=[\s"'`]|$)/.test(line))
				.map((line) => `${path.slice(ROOT.length + 1)}: ${line.trim()}`),
		);
		expect(found).toEqual([]);
	});

	// Rust writes messages the app shows (errors, notes): its string literals follow the rule too.
	it("has none in the messages Rust writes", () => {
		const rust = (dir: string): string[] =>
			readdirSync(dir).flatMap((name) => {
				const path = join(dir, name);
				if (statSync(path).isDirectory()) return name === "tests" ? [] : rust(path);
				return name.endsWith(".rs") && !/tests?\.rs$/.test(name) ? [path] : [];
			});
		// The desktop shell and the workspace's crates: the core's errors, the duly command's output.
		const dirs = [["src-tauri", "src"], ["crates", "core", "src"], ["crates", "cli", "src"], ["crates", "adapters", "src"]];
		const found = dirs.flatMap((dir) => rust(join(ROOT, "..", ...dir))).flatMap((path) =>
			readFileSync(path, "utf8")
				.split("\n")
				.filter((line) => !line.trim().startsWith("//"))
				.filter((line) => /"[^"]*(…|\.\.\.)[^"]*"/.test(line.replace(/\\"/g, "'")))
				.map((line) => `${path}: ${line.trim()}`),
		);
		expect(found).toEqual([]);
	});
});
