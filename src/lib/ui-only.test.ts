// Hard rule: the app is built from our own components ($lib/ui). Screens never use the UI library
// directly (bits-ui, the vendor folder: lint-enforced) and never draw their own controls or
// loading states: a raw <button>, <input>, <select>, <textarea> or <dialog>, or a written
// "Loading"/"Opening" line, goes through Button, Input, Select, Textarea, Dialog or Loading.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const ROOT = join(__dirname, "..");
const UI = join(ROOT, "lib", "ui");

/** App files: everything outside $lib/ui and test harnesses. */
function files(dir: string): string[] {
	return readdirSync(dir).flatMap((name) => {
		const path = join(dir, name);
		if (statSync(path).isDirectory()) return path === UI || name === "test" ? [] : files(path);
		return name.endsWith(".svelte") ? [path] : [];
	});
}

const markup = (source: string) =>
	source.replace(/<!--[\s\S]*?-->/g, "").replace(/<script[\s\S]*?<\/script>/g, "");

function find(pattern: RegExp) {
	return files(ROOT).flatMap((path) =>
		markup(readFileSync(path, "utf8"))
			.split("\n")
			.filter((line) => pattern.test(line))
			.map((line) => `${path.slice(ROOT.length + 1)}: ${line.trim()}`),
	);
}

describe("App screens", () => {
	it("use our components, never raw controls", () => {
		// A tag may end its line, its attributes on the lines below.
		expect(find(/<(button|input|select|textarea|dialog)([\s>]|$)/)).toEqual([]);
	});

	it("show loading with the Loading spinner, never a written line", () => {
		expect(find(/>\s*(Loading|Opening)\s*</)).toEqual([]);
	});
});
