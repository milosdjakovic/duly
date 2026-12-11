// Pieces every record form shares (companies, clients): labeled values, custom fields, and the
// helpers that turn a draft back into the record without writing empty values (VAULT-05).

export type Labeled = { label: string; value: string; [extra: string]: unknown };
export type CustomField = {
	key?: string;
	label: string;
	value: string;
	type?: string;
	show_on_pdf?: string;
	[extra: string]: unknown;
};

// JSON copy: works on Svelte state proxies (structuredClone doesn't); the data is plain JSON.
export const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v)) as T;

/** Sets `obj[key]` to the trimmed text, or removes the key when it's empty. */
export function put<T extends object>(obj: T, key: keyof T & string, text: string) {
	const v = text.trim();
	if (v) (obj as Record<string, unknown>)[key] = v;
	else delete (obj as Record<string, unknown>)[key];
}

export function putList<T extends object, V>(obj: T, key: keyof T & string, list: V[]) {
	if (list.length) (obj as Record<string, unknown>)[key] = list;
	else delete (obj as Record<string, unknown>)[key];
}

export const filled = (l: Labeled) => l.label.trim() !== "" || l.value.trim() !== "";
export const trimmed = (l: Labeled): Labeled => ({
	...l,
	label: l.label.trim(),
	value: l.value.trim(),
});

/** Address text (one line per row) → the lines, empty ones left out. */
export const lines = (text: string) =>
	text
		.split("\n")
		.map((l) => l.trim())
		.filter(Boolean);

/** Custom fields as the file wants them: empty ones dropped, unset parts removed. New fields get
 * their placeholder key from Rust on save. */
export function customFields(list: CustomField[]): CustomField[] {
	return list
		.filter((c) => c.label.trim() !== "" || c.value.trim() !== "")
		.map((c) => {
			const f: CustomField = { ...copy(c), label: c.label.trim() };
			if (!f.key) delete f.key;
			if (!f.type) delete f.type;
			if (!f.show_on_pdf) delete f.show_on_pdf;
			return f;
		});
}
