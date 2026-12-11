// The app icon: the macOS glass icon is bundled next to the flat ones, and its layers exist.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const TAURI = join(__dirname, "../../src-tauri");

describe("the app icon", () => {
	it("bundles the Icon Composer icon with the flat fallbacks", () => {
		const conf = JSON.parse(readFileSync(join(TAURI, "tauri.conf.json"), "utf8"));
		expect(conf.bundle.icon).toEqual(
			expect.arrayContaining(["icons/icon.icns", "icons/icon.ico", "icons/Duly.icon"]),
		);
	});

	it("has its sheet, folds and lines as separate glass layers, each file present", () => {
		const icon = JSON.parse(readFileSync(join(TAURI, "icons/Duly.icon/icon.json"), "utf8"));
		const layers = icon.groups.flatMap((g: { layers: { "image-name": string }[] }) =>
			g.layers.map((l) => l["image-name"]),
		);
		expect(layers.sort()).toEqual(["folds.svg", "lines.svg", "sheet.svg"]);
		for (const l of layers) expect(existsSync(join(TAURI, "icons/Duly.icon/Assets", l))).toBe(true);
		expect(icon.groups.every((g: { translucency?: { enabled: boolean } }) => g.translucency?.enabled)).toBe(true);
	});
});
