<!--
  InvoiceFilters: the row above the Invoices list that narrows it: client, company (when there is
  more than one), status, issue dates from and to, amounts from and to, and Clear. Options come
  from the invoices listed; filtering is `passes` (find.ts) on the list already loaded.
  <InvoiceFilters {cards} {companies} bind:filters />
-->
<script lang="ts">
	import type { InvoiceCard } from "$lib/api";
	import { Button, Input, Select } from "$lib/ui";
	import {
		NO_FILTERS,
		parseAmount,
		range,
		type DatePreset,
		type Filters,
		type Status,
	} from "./find";

	let {
		cards,
		companies = {},
		filters = $bindable({ ...NO_FILTERS }),
	}: {
		cards: InvoiceCard[];
		/** Company names by file name; a company without one shows its file name. */
		companies?: Record<string, string>;
		filters?: Filters;
	} = $props();

	const ALL = "all";
	const unique = (pairs: [string, string][]) =>
		[...new Map(pairs).entries()]
			.map(([value, label]) => ({ value, label }))
			.sort((a, b) => a.label.localeCompare(b.label));
	const clients = $derived(
		unique(cards.filter((c) => c.client).map((c) => [c.client!, c.client_name || c.client!])),
	);
	const ownCompanies = $derived(
		unique(
			cards
				.filter((c) => c.identity)
				.map((c) => [c.identity!, companies[c.identity!] ?? c.identity!]),
		),
	);
	const STATUSES: { value: Status | typeof ALL; label: string }[] = [
		{ value: ALL, label: "Any status" },
		{ value: "outstanding", label: "Outstanding" },
		{ value: "overdue", label: "Overdue" },
		{ value: "paid", label: "Paid" },
		{ value: "draft", label: "Draft" },
		{ value: "cancelled", label: "Cancelled" },
	];

	// Text fields in this row wear the selects' fill, so the row reads as one.
	const FILLED = "border-transparent bg-control dark:bg-control";

	// Dates: a preset, or a custom range whose two fields show only then (filled with this month).
	const DATES = [
		{ value: ALL, label: "Any date" },
		{ value: "this-month", label: "This month" },
		{ value: "last-month", label: "Last month" },
		{ value: "this-year", label: "This year" },
		{ value: "last-year", label: "Last year" },
		{ value: "custom", label: "Custom range" },
	];
	let dates = $state(ALL);
	const today = () => new Date().toLocaleDateString("sv-SE");
	function pickDates(v: string) {
		dates = v;
		if (v === ALL) return set({ from: null, to: null });
		const [from, to] = range(v === "custom" ? "this-month" : (v as DatePreset), today());
		set({ from, to });
	}

	// The amount fields keep what was typed; the filter gets minor units once it reads as one.
	let minText = $state("");
	let maxText = $state("");
	const set = (patch: Partial<Filters>) => (filters = { ...filters, ...patch });
	const any = $derived(Object.values(filters).some((v) => v !== null) || minText || maxText);
	function clear() {
		minText = maxText = "";
		dates = ALL;
		filters = { ...NO_FILTERS };
	}
</script>

<div class="mb-6 flex flex-wrap items-center gap-2" role="group" aria-label="Filters">
	<Select
		aria-label="Client"
		class="w-40"
		items={[{ value: ALL, label: "All clients" }, ...clients]}
		value={filters.client ?? ALL}
		onchange={(v) => set({ client: v === ALL ? null : v })}
	/>
	{#if ownCompanies.length > 1}
		<Select
			aria-label="Company"
			class="w-40"
			items={[{ value: ALL, label: "All companies" }, ...ownCompanies]}
			value={filters.company ?? ALL}
			onchange={(v) => set({ company: v === ALL ? null : v })}
		/>
	{/if}
	<Select
		aria-label="Status"
		class="w-36"
		items={STATUSES}
		value={filters.status ?? ALL}
		onchange={(v) => set({ status: v === ALL ? null : (v as Status) })}
	/>
	<Select
		aria-label="Date"
		class="w-36"
		items={DATES}
		value={dates}
		onchange={(v) => pickDates(v)}
	/>
	{#if dates === "custom"}
		<Input
			type="date"
			aria-label="Issued from"
			title="Issued from"
			class="w-38 {FILLED}"
			value={filters.from ?? ""}
			oninput={(e) => set({ from: e.currentTarget.value || null })}
		/>
		<Input
			type="date"
			aria-label="Issued to"
			title="Issued to"
			class="w-38 {FILLED}"
			value={filters.to ?? ""}
			oninput={(e) => set({ to: e.currentTarget.value || null })}
		/>
	{/if}
	<Input
		aria-label="Amount from"
		placeholder="Amount from"
		inputmode="decimal"
		class="w-28 {FILLED}"
		bind:value={minText}
		oninput={() => set({ min: parseAmount(minText.trim()) })}
	/>
	<Input
		aria-label="Amount to"
		placeholder="Amount to"
		inputmode="decimal"
		class="w-28 {FILLED}"
		bind:value={maxText}
		oninput={() => set({ max: parseAmount(maxText.trim()) })}
	/>
	{#if any}
		<Button variant="tertiary" onclick={clear}>Clear filters</Button>
	{/if}
</div>
