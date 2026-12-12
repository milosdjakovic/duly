// The placeholder picker shared by Input and Textarea (F044): the list's matching, putting
// `{{key}}` into the field, and the inline list "/" opens.

export type PlaceholderOption = {
	/** What goes between `{{` and `}}`. */
	key: string;
	/** A value it could have, shown beside it. */
	example?: string;
};

type Control = HTMLInputElement | HTMLTextAreaElement;

/** Options whose key, or a word of it, starts with `q`. Only word starts: "07/09" and
 * "invoices/2026" match nothing, so the inline list closes and the text stays. */
export function matchPlaceholders(items: PlaceholderOption[], q: string) {
	const query = q.toLowerCase();
	if (!query) return items;
	const first: PlaceholderOption[] = [];
	const rest: PlaceholderOption[] = [];
	for (const item of items) {
		const key = item.key.toLowerCase();
		if (key.startsWith(query)) first.push(item);
		else if (key.split(/[._]/).some((w) => w.startsWith(query))) rest.push(item);
	}
	return [...first, ...rest];
}

/** Replaces `start..end` of the field with `text`, puts the caret after it and tells the field
 * (an input event, so bound values and handlers follow). */
export function insertText(el: Control, start: number, end: number, text: string) {
	el.value = el.value.slice(0, start) + text + el.value.slice(end);
	el.focus();
	const at = start + text.length;
	el.setSelectionRange(at, at);
	el.dispatchEvent(new Event("input", { bubbles: true }));
}

/** The list "/" opens in a field: typing after it searches; Enter, Tab or a click puts the
 * placeholder in place of "/" and the search; Esc, or no match (a space never matches), closes and keeps the text. */
export class SlashPicker {
	open = $state(false);
	query = $state("");
	active = $state(0);
	#at = -1;
	#before = "";
	#items: () => PlaceholderOption[];
	#el: () => Control | null;

	constructor(items: () => PlaceholderOption[], el: () => Control | null) {
		this.#items = items;
		this.#el = el;
	}

	/** Where the "/" that opened the list is in the field's text; -1 when closed. */
	get at() {
		return this.#at;
	}

	get matches() {
		return matchPlaceholders(this.#items(), this.query);
	}

	/** The field's text before a key changes it. */
	keydown(e: KeyboardEvent) {
		const el = this.#el();
		if (el) this.#before = el.value;
		if (!this.open) return;
		const n = this.matches.length;
		if (e.key === "ArrowDown" || e.key === "ArrowUp") {
			e.preventDefault();
			if (n) this.active = (this.active + (e.key === "ArrowDown" ? 1 : n - 1)) % n;
		} else if ((e.key === "Enter" || e.key === "Tab") && n) {
			e.preventDefault();
			this.pick(this.matches[this.active].key);
		} else if (e.key === "Escape") {
			e.preventDefault();
			e.stopPropagation();
			this.close();
		}
	}

	input() {
		const el = this.#el();
		if (!el) return;
		const v = el.value;
		const caret = el.selectionStart ?? v.length;
		const before = this.#before;
		this.#before = v;
		const typedSlash =
			v.length === before.length + 1 &&
			v[caret - 1] === "/" &&
			v.slice(0, caret - 1) + v.slice(caret) === before;
		if (typedSlash) {
			this.#at = caret - 1;
			this.query = "";
			this.active = 0;
			this.open = true;
			return;
		}
		if (!this.open) return;
		const q = v.slice(this.#at + 1, caret);
		if (caret <= this.#at || v[this.#at] !== "/") return this.close();
		this.query = q;
		this.active = 0;
		if (!this.matches.length) this.close();
	}

	pick(key: string) {
		const el = this.#el();
		const start = this.#at;
		const end = start + 1 + this.query.length;
		this.close();
		if (el && start >= 0) insertText(el, start, end, `{{${key}}}`);
	}

	close() {
		this.open = false;
		this.#at = -1;
		this.query = "";
	}
}
