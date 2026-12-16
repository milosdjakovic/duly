<!--
  Palette: the app's ⌘K. Finds records (clients, invoices, services, schedules, companies), places
  (sections, Settings tabs) and actions, ranked together (search.ts). A query starting with ">"
  lists only actions; `records` (⌘O) lists only records. With nothing typed: recent places first.
  Picking a place or record calls `onopen`, an action runs. The shell asks the leave guard.
-->
<script lang="ts" module>
	import type { Component } from "svelte";
	/** Where a pick goes: a section, maybe a record in it, maybe a Settings tab. */
	export type Target = { section: string; record: string | null; tab?: string; anchor?: string };
	export type PaletteAction = {
		id: string;
		label: string;
		icon: Component;
		shortcut?: string;
		/** Other words that find it, e.g. "add" for New client. */
		keywords?: string[];
		run: () => void;
	};
	export type PalettePlace = { id: string; label: string; icon: Component; shortcut?: string };
</script>

<script lang="ts">
	import { untrack } from "svelte";
	import { commands } from "$lib/api";
	import { countryName } from "$lib/data/countries";
	import { CommandPalette, type PaletteGroup, type PaletteItem } from "$lib/ui";
	import { lastList } from "../lists";
	import { SETTINGS_TABS, useShell } from "../shell.svelte";
	import { means } from "../invoices/find";
	import { rank, score, type Searchable } from "./search";

	let {
		open = $bindable(false),
		query = $bindable(""),
		active = $bindable(false),
		records = false,
		places,
		actions,
		icons,
		onopen,
	}: {
		open?: boolean;
		query?: string;
		/** Records only (⌘O). */
		records?: boolean;
		/** Open or still closing (CommandPalette). */
		active?: boolean;
		/** The sections, in the sidebar's order, Settings last. */
		places: PalettePlace[];
		actions: PaletteAction[];
		/** Each section's icon. */
		icons: Record<string, Component>;
		onopen: (target: Target) => void;
	} = $props();

	const shell = useShell();

	type Entry = Searchable & PaletteItem & { pick: () => void; kind: string };
	type Found = { section: string; heading: string; entries: Entry[] };

	let found = $state.raw<Found[]>([]);

	const SECTIONS = [
		["clients", "Clients", "Client"],
		["invoices", "Invoices", "Invoice"],
		["schedules", "Schedules", "Schedule"],
		["services", "Services", "Service"],
		["companies", "Companies", "Company"],
	] as const;

	function record(
		section: string,
		id: string,
		label: string,
		keywords: (string | null | undefined)[],
	): Entry {
		const kind = SECTIONS.find(([s]) => s === section)?.[2] ?? section;
		return {
			id: `${section}:${id}`,
			label,
			// The group's heading names the section; a recent place (mixed sections) says it.
			keywords: [...keywords.filter((k): k is string => !!k), kind],
			icon: icons[section],
			kind: "record",
			pick: () => onopen({ section, record: id }),
		};
	}

	/** Every record, from the lists the sections last showed and then fresh from the vault. */
	async function load() {
		const put = (section: string, entries: Entry[]) => {
			const heading = SECTIONS.find(([s]) => s === section)?.[1] ?? section;
			found = [...found.filter((f) => f.section !== section), { section, heading, entries }].sort(
				(a, b) =>
					SECTIONS.findIndex(([s]) => s === a.section) -
					SECTIONS.findIndex(([s]) => s === b.section),
			);
		};
		const clients = (cards: typeof lastList.clients) =>
			put(
				"clients",
				(cards ?? []).map((c) =>
					record("clients", c.slug, c.name, [
						c.country,
						c.country ? countryName(c.country) : null,
						c.currency,
						...c.tags,
					]),
				),
			);
		const invoices = (cards: typeof lastList.invoices) =>
			put(
				"invoices",
				(cards ?? []).map((c) => ({
					...record("invoices", c.path, `${c.number ?? "Draft"} ${c.client_name}`, [
						c.client_name,
						c.status,
						c.issue_date,
						c.kind === "credit_note" ? `credit note ${c.credits ?? ""}` : null,
					]),
					// A month, year, status or amount finds it too ("2026-02", "unpaid", "250").
					means: (word: string) => means(word, c),
				})),
			);
		const services = (cards: typeof lastList.services) =>
			put(
				"services",
				(cards ?? []).map((c) => record("services", c.slug, c.name, [c.unit, c.currency])),
			);
		const companies = (cards: typeof lastList.companies) =>
			put(
				"companies",
				(cards ?? []).map((c) => record("companies", c.slug, c.display_name || c.name, [c.name])),
			);
		// Start from what the sections hold now: nothing of another vault opened meanwhile
		// (lists.ts forgets on a vault change; schedules have no cached list).
		found = [];
		clients(lastList.clients);
		invoices(lastList.invoices);
		services(lastList.services);
		companies(lastList.companies);
		// Each list on its own: one that can't be read leaves the others (and its old entries) be.
		const fetch = <T,>(read: () => Promise<T>, show: (value: T) => void) =>
			Promise.resolve()
				.then(read)
				.then(show)
				.catch(() => {});
		await Promise.all([
			fetch(() => commands.listClients(), clients),
			fetch(() => commands.listInvoices(), invoices),
			fetch(
				() => commands.listServices(),
				(s) => services(s.cards),
			),
			fetch(() => commands.listCompanies(), companies),
			fetch(
				() => commands.listSchedules(),
				(cards) =>
					put(
						"schedules",
						cards.map((c) => record("schedules", c.slug, c.name, [c.client_name, c.cadence])),
					),
			),
		]);
	}

	// Each time it opens; what loading reads and writes isn't what this effect waits for.
	$effect(() => {
		if (open) untrack(load);
	});

	const placeEntries = $derived<Entry[]>([
		...places.map((p) => ({
			id: `place:${p.id}`,
			label: p.label,
			icon: p.icon,
			shortcut: p.shortcut,
			kind: "place",
			pick: () => onopen({ section: p.id, record: null }),
		})),
		...SETTINGS_TABS.map((t) => ({
			id: `tab:${t.id}`,
			label: t.label,
			keywords: ["Settings"],
			hint: "Settings",
			icon: icons.settings,
			kind: "place",
			pick: () => onopen({ section: "settings", record: null, tab: t.id }),
		})),
		// The Email tab's second section, found by its own name too.
		{
			id: "tab:email:templates",
			label: "Email templates",
			keywords: ["Settings"],
			hint: "Settings",
			icon: icons.settings,
			kind: "place",
			pick: () => onopen({ section: "settings", record: null, tab: "email", anchor: "templates" }),
		},
	]);

	const actionEntries = $derived<Entry[]>(
		actions.map((a) => ({
			id: `do:${a.id}`,
			label: a.label,
			icon: a.icon,
			shortcut: a.shortcut,
			keywords: a.keywords,
			kind: "action",
			pick: a.run,
		})),
	);

	/** Where the user was lately, newest first, each once, not where they are now. */
	const recent = $derived.by<Entry[]>(() => {
		if (!shell) return [];
		const places = shell.history.places.slice(0, shell.history.at).reverse();
		const here = shell.history.places[shell.history.at];
		const seen = [here ? `${here.section}:${here.record}:${here.tab ?? ""}` : ""];
		const out: Entry[] = [];
		for (const p of places) {
			const key = `${p.section}:${p.record}:${p.tab ?? ""}`;
			if (seen.includes(key) || p.record?.startsWith("+")) continue;
			if (records && !p.record) continue;
			seen.push(key);
			out.push({
				id: `recent:${key}`,
				label: p.label,
				hint: p.record
					? SECTIONS.find(([s]) => s === p.section)?.[2]
					: p.tab
						? "Settings"
						: undefined,
				icon: icons[p.section],
				kind: "recent",
				pick: () => onopen({ section: p.section, record: p.record, tab: p.tab }),
			});
			if (out.length === 5) break;
		}
		return out;
	});

	const actionsOnly = $derived(query.trimStart().startsWith(">"));
	const typed = $derived((actionsOnly ? query.trimStart().slice(1) : query).trim());

	const groups = $derived.by<(PaletteGroup & { best: number })[]>(() => {
		const group = (heading: string, entries: Entry[], limit: number) => {
			const items = rank(typed, entries).slice(0, limit);
			return { heading, items, best: items.length ? score(typed, items[0]) : 0 };
		};
		if (actionsOnly) return [group("Actions", actionEntries, 50)];
		const many = typed ? (records ? 20 : 5) : records ? 5 : 0;
		const recordGroups = found.map((f) => group(f.heading, f.entries, many));
		if (!typed) {
			const start = [{ heading: "Recent", items: recent, best: 0 }];
			return records
				? [...start, ...recordGroups]
				: [
						...start,
						// The sections and Settings; its tabs show once something is typed.
						group(
							"Go to",
							placeEntries.filter((p) => !p.id.startsWith("tab:")),
							50,
						),
						group("Actions", actionEntries, 50),
					];
		}
		const all = records
			? recordGroups
			: [group("Go to", placeEntries, 5), ...recordGroups, group("Actions", actionEntries, 5)];
		// The group with the best match comes first; ties keep this order.
		return all
			.map((g, i) => ({ g, i }))
			.sort((a, b) => b.g.best - a.g.best || a.i - b.i)
			.map((x) => x.g);
	});

	const entries = $derived(
		new Map(
			[...recent, ...placeEntries, ...actionEntries, ...found.flatMap((f) => f.entries)].map(
				(e) => [e.id, e],
			),
		),
	);
</script>

<CommandPalette
	bind:open
	bind:query
	bind:active
	label={records ? "Open a record" : "Go to or do"}
	shortcut="⌘K"
	placeholder={records ? "Find a client, invoice or other record" : "Search (type > for commands)"}
	{groups}
	empty={typed ? `Nothing matches “${typed}”.` : "Nothing here yet."}
	onselect={(item) => entries.get(item.id)?.pick()}
/>
