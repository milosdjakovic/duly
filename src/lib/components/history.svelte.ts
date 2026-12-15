// Where the user has been, for the shell's back and forward buttons (⌘[ and ⌘]).
// A place is a section, a Settings tab, or a record open in a section. Pure logic: AppShell owns
// one, screens report where they are, and going back asks the screen to reopen the place.

export type Place = {
	section: string;
	/** The record open in the section (a slug, or an invoice's path); null for its list. */
	record: string | null;
	/** The Settings tab, for section "settings". */
	tab?: string;
	/** How the place is named in the back and forward menus, e.g. "Example Ltd". */
	label: string;
};

/** The record of a form for something not saved yet ("New client"). */
export const NEW = "+new";
/** After an invoice's path, its record when its PDF is shown on its own ("…/x.toml#pdf"). */
export const PDF = "#pdf";
/** Asked of Invoices from the command palette: open the import. Never a place in the history. */
export const IMPORT = "+import";

/** How many places the back and forward lists show. */
export const LISTED = 10;

/** A place in a back or forward list, and how many steps away its nearest visit is. */
export type Listed = { place: Place; steps: number };

/** How many places are kept; the oldest go first. */
export const KEEP = 50;

const same = (a: Place, b: Place) =>
	a.section === b.section && a.record === b.record && (a.tab ?? "") === (b.tab ?? "");
/** `p` is `top` or below it: a record of its list, or its record's PDF ("…#pdf"). */
const under = (top: Place, p: Place) =>
	p.section === top.section &&
	(p.tab ?? "") === (top.tab ?? "") &&
	(top.record === null || p.record === top.record || !!p.record?.startsWith(top.record + "#"));
const keyOf = (p: Place) => `${p.section} ${p.tab ?? ""} ${p.record ?? ""}`;

export class History {
	places = $state<Place[]>([]);
	at = $state(-1);

	get here(): Place | null {
		return this.places[this.at] ?? null;
	}
	get canBack() {
		return this.at > 0;
	}
	get canForward() {
		return this.at < this.places.length - 1;
	}
	/** Places behind, nearest first (the back menu). */
	get behind(): Place[] {
		return this.places.slice(0, Math.max(this.at, 0)).reverse();
	}
	/** Places ahead, nearest first (the forward menu). */
	get ahead(): Place[] {
		return this.places.slice(this.at + 1);
	}

	/** The back (-1) or forward (1) list: each place once, at its nearest visit, never the place
	 *  shown now, nearest first, at most LISTED. Going back and forth between two sections leaves
	 *  many visits; the list stays short and every line is somewhere else. */
	list(way: -1 | 1): Listed[] {
		const here = this.here;
		const seen: string[] = here ? [keyOf(here)] : [];
		const out: Listed[] = [];
		for (let i = this.at + way; i >= 0 && i < this.places.length && out.length < LISTED; i += way) {
			const place = this.places[i];
			const key = keyOf(place);
			if (seen.includes(key)) continue;
			seen.push(key);
			out.push({ place, steps: i - this.at });
		}
		return out;
	}

	/** Records a new place. Places ahead are dropped, as in a browser. The same place again only
	 *  renames it (a record's name loads after it opens). */
	visit(place: Place) {
		const here = this.here;
		if (here && same(here, place)) {
			this.places[this.at] = place;
			return;
		}
		// A new record just saved takes the place of its blank form.
		if (here && here.record === NEW && place.record && here.section === place.section) {
			this.places[this.at] = place;
			this.places = this.places.slice(0, this.at + 1);
			return;
		}
		// Back up a level (an invoice again after its PDF, a list again after its records): the
		// loop under it closes, so Back goes up the way it came down, not around the loop again.
		for (let j = this.at - 1; j >= 0; j--) {
			if (!same(this.places[j], place)) continue;
			if (this.places.slice(j + 1, this.at + 1).every((p) => under(place, p))) {
				this.places = [...this.places.slice(0, j), place];
				this.at = j;
				return;
			}
			break;
		}
		this.places = [...this.places.slice(0, this.at + 1), place].slice(-KEEP);
		this.at = this.places.length - 1;
	}

	/** Records arriving at a section from the sidebar or a shortcut. Already in it (back or forward
	 *  just landed on one of its records), nothing changes. */
	enter(place: Place) {
		const here = this.here;
		if (here && here.section === place.section && (here.tab ?? "") === (place.tab ?? "")) return;
		this.visit(place);
	}

	/** Moves `steps` places (negative: back) and returns the place to show, or null at an end. */
	go(steps: number): Place | null {
		const to = this.at + steps;
		if (steps === 0 || to < 0 || to >= this.places.length) return null;
		this.at = to;
		return this.places[to];
	}
}
