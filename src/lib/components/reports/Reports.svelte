<!--
  Reports (F018): income, unpaid invoices by age, and tax for a period. A row of filters on top
  (period, company, client), then a tab per report. Everything is worked out in Rust
  (`reports.rs`); this screen picks what to ask for and shows the tables. Unpaid is as of today,
  so the period hides there. Each tab saves as CSV, with the rows shown.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { lastList } from "../lists";
	import {
		commands,
		errorText,
		onVaultChanged,
		pickFolder,
		touches,
		type Income,
		type IncomeRow,
		type NamedPeriod,
		type ReportFilter,
		type ReportKind,
		type TaxReport,
		type Unpaid,
	} from "$lib/api";
	import { formatMoney } from "$lib/money";
	import { Button, Input, Loading, Select, Tabs } from "$lib/ui";
	import PaneHelp from "../record/PaneHelp.svelte";
	import { useShell } from "../shell.svelte";
	import { formatDate } from "../invoices/format";

	const shell = useShell();
	const TABS: { id: ReportKind; label: string }[] = [
		{ id: "income", label: "Income" },
		{ id: "unpaid", label: "Unpaid" },
		{ id: "tax", label: "Tax" },
	];
	const ALL = "all";
	const CUSTOM = "custom";
	// Text fields in this row wear the selects' fill, so the row reads as one (as Invoices).
	const FILLED = "border-transparent bg-control dark:bg-control";

	let tab = $state<ReportKind>("income");
	// What it showed last time, so it comes back at once at its full size (NAV-19).
	const last = lastList.reports;
	let periods = $state<NamedPeriod[]>(last?.periods ?? []);
	let period = $state("this-year");
	let from = $state("");
	let to = $state("");
	let company = $state(ALL);
	let client = $state(ALL);
	let clients = $state<{ value: string; label: string }[]>(last?.clients ?? []);
	let companies = $state<{ value: string; label: string }[]>(last?.companies ?? []);

	// Each tab's last result, with the filter it was asked for: a result for another filter
	// doesn't show (nor saves) as if it were this one's.
	let incomeGot = $state<{ key: string; data: Income } | null>(last?.income ?? null);
	let unpaidGot = $state<{ key: string; data: Unpaid } | null>(last?.unpaid ?? null);
	let taxGot = $state<{ key: string; data: TaxReport } | null>(last?.tax ?? null);
	let error = $state("");
	let saved = $state("");
	let busy = $state(false);

	const filter = $derived<ReportFilter>({
		from,
		to,
		company: company === ALL ? null : company,
		client: client === ALL ? null : client,
	});

	function pickPeriod(id: string) {
		period = id;
		const p = periods.find((x) => x.id === id);
		if (p) [from, to] = [p.from, p.to];
	}

	if (periods.length) pickPeriod(period);
	$effect(() => {
		if (!periods.length) return;
		lastList.reports = $state.snapshot({
			periods,
			clients,
			companies,
			income: incomeGot,
			unpaid: unpaidGot,
			tax: taxGot,
		});
	});

	onMount(async () => {
		try {
			const [ps, cl, co] = await Promise.all([
				commands.reportPeriods(),
				commands.listClients(),
				commands.listCompanies(),
			]);
			periods = ps;
			pickPeriod(period);
			const sorted = (l: { value: string; label: string }[]) =>
				l.sort((a, b) => a.label.localeCompare(b.label));
			clients = sorted(cl.map((c) => ({ value: c.slug, label: c.name || c.slug })));
			companies = sorted(co.map((c) => ({ value: c.slug, label: c.name || c.slug })));
		} catch (e) {
			error = errorText(e);
		}
	});

	const key = $derived(JSON.stringify(filter));
	const income = $derived(incomeGot?.key === key ? incomeGot.data : null);
	const unpaid = $derived(unpaidGot?.key === key ? unpaidGot.data : null);
	const tax = $derived(taxGot?.key === key ? taxGot.data : null);

	let asked = 0;
	async function load() {
		if (!from || !to) return;
		const ask = ++asked;
		const f = $state.snapshot(filter);
		const k = JSON.stringify(f);
		try {
			if (tab === "income") {
				const r = await commands.reportIncome(f);
				if (ask === asked) incomeGot = { key: k, data: r };
			} else if (tab === "unpaid") {
				const r = await commands.reportUnpaid(f);
				if (ask === asked) unpaidGot = { key: k, data: r };
			} else {
				const r = await commands.reportTax(f);
				if (ask === asked) taxGot = { key: k, data: r };
			}
			if (ask === asked) error = "";
		} catch (e) {
			if (ask === asked) error = errorText(e);
		}
	}
	$effect(() => {
		void [tab, filter];
		saved = "";
		load();
	});
	onMount(() =>
		onVaultChanged((paths) => {
			if (["invoices/", "clients/", "companies/", "tax.toml"].some((p) => touches(paths, p)))
				load();
		}),
	);

	async function save() {
		busy = true;
		saved = "";
		try {
			const folder = await pickFolder("Save the CSV in");
			if (folder)
				saved = `Saved ${await commands.exportReportCsv(tab, $state.snapshot(filter), folder)}`;
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	/** The rows of one currency, in the order given. */
	const of = <T extends { currency: string }>(rows: T[], currency: string) =>
		rows.filter((r) => r.currency === currency);
	const money = (minor: number | null, currency: string) => formatMoney(minor ?? 0, currency);
	/** Empty for nothing, so the amounts that matter stand out. */
	const some = (minor: number | null, currency: string) => (minor ? money(minor, currency) : "");
	/** "20 %", with the category when it tells two rates apart ("0 % (E)"); none for no code. */
	const rate = (bp: number, category: string) =>
		category ? `${(bp / 100).toLocaleString("en")} % (${category})` : "No tax code";

	const shown = $derived(tab === "income" ? income : tab === "unpaid" ? unpaid : tax);
	const empty = $derived(
		tab === "income"
			? !income?.totals.length
			: tab === "unpaid"
				? !unpaid?.rows.length
				: !tax?.rows.length,
	);
</script>

<PaneHelp
	about="About reports"
	text="Income: what you billed, by issue date (a credit note takes off on its own date), and what you received, by payment date. Unpaid: what each client owes today, by days past the due date. Tax: the tax on invoices supplied in the period, per rate, with the codes that gave it. Drafts and cancelled invoices don't count. Each currency has its own total; nothing is converted."
/>

{#snippet incomeTable(title: string, head: string, rows: IncomeRow[], total: IncomeRow, id: string)}
	<section aria-labelledby={id} class="flex flex-col gap-3">
		<h3 {id} class="font-semibold">{title}</h3>
		<table
			class="w-full text-sm [&_td+td]:pl-4 [&_td+td]:whitespace-nowrap [&_th]:align-bottom [&_th+th]:pl-4"
		>
			<thead class="text-left text-muted-foreground">
				<tr>
					<th class="py-1.5 font-normal">{head}</th>
					<th class="py-1.5 text-right font-normal">Billed</th>
					<th class="py-1.5 text-right font-normal">Received</th>
					<th class="py-1.5 text-right font-normal">Invoices</th>
				</tr>
			</thead>
			<tbody class="tabular-nums">
				{#each rows as r (r.label)}
					<tr class="border-t border-border">
						<td class="py-2 font-medium">{r.label}</td>
						<td class="py-2 text-right">{some(r.billed, r.currency)}</td>
						<td class="py-2 text-right">{some(r.received, r.currency)}</td>
						<td class="py-2 text-right">{r.invoices || ""}</td>
					</tr>
				{/each}
			</tbody>
			<tfoot class="tabular-nums">
				<tr class="border-t-2 border-border font-semibold">
					<td class="py-2">Total</td>
					<td class="py-2 text-right">{money(total.billed, total.currency)}</td>
					<td class="py-2 text-right">{money(total.received, total.currency)}</td>
					<td class="py-2 text-right">{total.invoices}</td>
				</tr>
			</tfoot>
		</table>
	</section>
{/snippet}

<div class="flex flex-col gap-content">
	<div class="flex flex-wrap items-center gap-2" role="group" aria-label="Filters">
		{#if tab === "unpaid"}
			<p class="h-9 content-center px-1 text-sm text-muted-foreground">
				As of today{unpaid ? `, ${formatDate(unpaid.as_of)}` : ""}
			</p>
		{:else}
			<Select
				aria-label="Period"
				class="w-40"
				items={[
					...periods.map((p) => ({ value: p.id, label: p.label })),
					{ value: CUSTOM, label: "Between dates" },
				]}
				value={period}
				onchange={(v) => (v === CUSTOM ? (period = CUSTOM) : pickPeriod(v))}
			/>
			{#if period === CUSTOM}
				<Input type="date" aria-label="From" class="w-40 {FILLED}" bind:value={from} />
				<Input type="date" aria-label="To" class="w-40 {FILLED}" bind:value={to} />
			{/if}
		{/if}
		{#if companies.length > 1}
			<Select
				aria-label="Company"
				class="w-44"
				items={[{ value: ALL, label: "All companies" }, ...companies]}
				bind:value={company}
			/>
		{/if}
		<Select
			aria-label="Client"
			class="w-44"
			items={[{ value: ALL, label: "All clients" }, ...clients]}
			bind:value={client}
		/>
		<Button variant="secondary" class="ml-auto" disabled={busy || !shown || empty} onclick={save}>
			Save as CSV
		</Button>
	</div>

	<Tabs label="Reports" items={TABS} bind:value={tab} controls="report-panel" id="report-tab" />

	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}
	{#if saved}
		<p role="status" class="text-sm text-muted-foreground">{saved}</p>
	{/if}

	<div
		id="report-panel"
		role="tabpanel"
		aria-labelledby="report-tab-{tab}"
		class="flex flex-col gap-8"
	>
		{#if !shown}
			{#if !error}<div class="relative h-24"><Loading /></div>{/if}
		{:else if empty}
			<p class="text-sm text-muted-foreground">
				{tab === "unpaid" ? "Nothing is owed." : "Nothing in this period."}
			</p>
		{:else if tab === "income" && income}
			{@const several = income.totals.length > 1}
			{#each income.totals as total (total.currency)}
				{@const suffix = several ? `, ${total.currency}` : ""}
				{@render incomeTable(
					`By month${suffix}`,
					"Month",
					of(income.by_month, total.currency),
					total,
					`months-${total.currency}`,
				)}
				{@render incomeTable(
					`By client${suffix}`,
					"Client",
					of(income.by_client, total.currency),
					total,
					`clients-${total.currency}`,
				)}
			{/each}
		{:else if tab === "unpaid" && unpaid}
			{#each unpaid.totals as total (total.currency)}
				<section aria-label="Unpaid, {total.currency}" class="overflow-x-auto">
					<table
						class="w-full text-sm [&_td+td]:pl-4 [&_td+td]:whitespace-nowrap [&_th]:align-bottom [&_th+th]:pl-4"
					>
						<thead class="text-left text-muted-foreground">
							<tr>
								<th class="py-1.5 font-normal">Client</th>
								{#each unpaid.groups as g (g)}
									<th class="py-1.5 text-right font-normal">{g}</th>
								{/each}
								<th class="py-1.5 text-right font-normal">Owed</th>
								<th class="py-1.5"><span class="sr-only">Actions</span></th>
							</tr>
						</thead>
						<tbody class="tabular-nums">
							{#each of(unpaid.rows, total.currency) as r (r.client_name)}
								<tr class="border-t border-border">
									<td class="py-2 font-medium">{r.client_name}</td>
									{#each r.groups as g, i (i)}
										<td class="py-2 text-right {i > 0 && g ? 'text-destructive' : ''}">
											{some(g, r.currency)}
										</td>
									{/each}
									<td class="py-2 text-right font-medium">{money(r.owed, r.currency)}</td>
									<td class="py-2 pl-3 text-right">
										{#if r.client}
											<Button
												variant="secondary"
												aria-label="Invoices of {r.client_name}"
												onclick={() =>
													shell?.showInvoices({
														client: r.client,
														company: filter.company ?? null,
														status: "outstanding",
													})}
											>
												Invoices
											</Button>
										{/if}
									</td>
								</tr>
							{/each}
						</tbody>
						<tfoot class="tabular-nums">
							<tr class="border-t-2 border-border font-semibold">
								<td class="py-2">Total</td>
								{#each total.groups as g, i (i)}
									<td class="py-2 text-right">{some(g, total.currency)}</td>
								{/each}
								<td class="py-2 text-right">{money(total.owed, total.currency)}</td>
								<td></td>
							</tr>
						</tfoot>
					</table>
				</section>
			{/each}
		{:else if tab === "tax" && tax}
			<table
				class="w-full text-sm [&_td+td]:pl-4 [&_td+td]:whitespace-nowrap [&_th]:align-bottom [&_th+th]:pl-4"
			>
				<thead class="text-left text-muted-foreground">
					<tr>
						{#if companies.length > 1}<th class="py-1.5 font-normal">Company</th>{/if}
						<th class="py-1.5 font-normal">Rate</th>
						<th class="py-1.5 font-normal">Tax codes</th>
						<th class="py-1.5 text-right font-normal">Invoices</th>
						<th class="py-1.5 text-right font-normal">Before tax</th>
						<th class="py-1.5 text-right font-normal">Tax</th>
					</tr>
				</thead>
				<tbody class="tabular-nums">
					{#each tax.rows as r (`${r.company} ${r.currency} ${r.category} ${r.rate_bp}`)}
						<tr class="border-t border-border">
							{#if companies.length > 1}<td class="py-2">{r.company_name}</td>{/if}
							<td class="py-2 font-medium">{rate(r.rate_bp, r.category)}</td>
							<td class="py-2">{r.codes.join(", ")}</td>
							<td class="py-2 text-right">{r.invoices}</td>
							<td class="py-2 text-right">{money(r.base, r.currency)}</td>
							<td class="py-2 text-right">{money(r.tax, r.currency)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</div>
</div>
