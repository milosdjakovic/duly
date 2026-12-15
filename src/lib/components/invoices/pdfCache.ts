// The PDF pages made lately, so going to an invoice's details and back to its PDF doesn't make
// the same PDF again. Kept by what they were made from (the invoice as the editor holds it), for
// a short while after their last use, and all forgotten when anything in the vault changes (a
// company, a client or the template may print differently).

/** How long pages are kept after they were last shown. */
export const KEEP_MS = 30_000;
/** How many PDFs are kept at most; the oldest go first. */
const MOST = 4;

type Entry = { key: string; pages: string[]; at: number };
let entries: Entry[] = [];

/** The pages made from `key` lately, or null; finding them keeps them a while longer. */
export function cachedPdf(key: string, now = Date.now()): string[] | null {
	entries = entries.filter((e) => now - e.at < KEEP_MS);
	const hit = entries.find((e) => e.key === key);
	if (!hit) return null;
	hit.at = now;
	return hit.pages;
}

export function keepPdf(key: string, pages: string[], now = Date.now()) {
	entries = [{ key, pages, at: now }, ...entries.filter((e) => e.key !== key)].slice(0, MOST);
}

export function forgetPdfs() {
	entries = [];
}
