// How the command palette ranks what it can find. Every word of the query must match the item's
// label or one of its keywords (a client's country, a tag). A label's start beats a word's start,
// which beats anywhere in it; a keyword's matches count below those, and a label's letters merely
// in order count least.
// Case and accents don't matter.

export type Searchable = {
	label: string;
	keywords?: string[];
	/** Whether the item answers a (folded) word by meaning: an invoice's month, status or amount. */
	means?: (word: string) => boolean;
};

const fold = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

/** How well one query word matches one text: 0 for not at all. A label's start, word start or
 *  inside (40, 30, 20) beats a keyword's (4, 3, 2), which beats the label's letters merely in
 *  order (1); a keyword's letters in order don't count. */
function wordScore(word: string, text: string, label: boolean): number {
	const field = label ? 10 : 1;
	if (text.startsWith(word)) return 4 * field;
	if (new RegExp(`(^|[^\\p{L}\\p{N}])${escape(word)}`, "u").test(text)) return 3 * field;
	if (text.includes(word)) return 2 * field;
	return label && inOrder(word, text) ? 1 : 0;
}

function inOrder(word: string, text: string) {
	let at = 0;
	for (const ch of word) {
		at = text.indexOf(ch, at) + 1;
		if (!at) return false;
	}
	return true;
}

const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** The item's score for the query: 0 when some word matches nothing. */
export function score(query: string, item: Searchable): number {
	const words = fold(query).split(/\s+/).filter(Boolean);
	const label = fold(item.label);
	const keywords = (item.keywords ?? []).map(fold);
	let total = 0;
	for (const word of words) {
		const best = Math.max(
			wordScore(word, label, true),
			...keywords.map((k) => wordScore(word, k, false)),
		);
		// A word the item answers by meaning (an invoice's month or status) counts like a word start.
		if (!best && item.means?.(word)) {
			total += 30;
			continue;
		}
		if (!best) return 0;
		total += best;
	}
	return total;
}

/** The items that match, best first; ties keep their order. An empty query keeps them all. */
export function rank<T extends Searchable>(query: string, items: T[]): T[] {
	if (!query.trim()) return items;
	return items
		.map((item, i) => ({ item, i, s: score(query, item) }))
		.filter((x) => x.s > 0)
		.sort((a, b) => b.s - a.s || a.i - b.i)
		.map((x) => x.item);
}
