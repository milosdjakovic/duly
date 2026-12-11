// The placeholders fields offer (F044), loaded from Rust when a screen asks and shared by its
// fields. `kind` says which: text (descriptions, emails), path (file paths: {{vault}} too), or
// number (an invoice number pattern's own parts).
import { commands, type Placeholder } from "$lib/api";
import type { PlaceholderOption } from "$lib/ui";

const NUMBER = ["prefix", "seq", "year", "yy", "identity.prefix"];

let all = $state<Placeholder[]>([]);
let loading: Promise<void> | null = null;

function load() {
	loading ??= (async () => {
		try {
			all = await commands.placeholders();
		} catch {
			// No list: the fields still take placeholders typed by hand.
		} finally {
			loading = null;
		}
	})();
}

/** The options for a kind of field; loads the list again, so new custom fields show. */
export function usePlaceholders(kind: "text" | "path" | "number" = "text") {
	load();
	return {
		get items(): PlaceholderOption[] {
			return all
				.filter((p) =>
					kind === "number" ? NUMBER.includes(p.key) : kind === "path" || !p.file_paths_only,
				)
				.map((p) => ({ key: p.key, example: p.example || undefined }));
		},
	};
}
