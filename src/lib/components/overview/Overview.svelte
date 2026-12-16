<!--
  Overview: the first screen. The numbers per currency, what to do (weeks to bill, drafts to
  send), what's late and due soon, who owes what, then the year month by month. Everything comes from one Rust call; the
  actions open the same dialogs as Schedules and Invoices.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { lastList } from "../lists";
	import {
		commands,
		errorText,
		onVaultChanged,
		touches,
		type Dashboard,
		type Late,
		type ScheduleCard,
		type VatLimit,
		type Conflict,
	} from "$lib/api";
	import { TriangleAlert } from "@lucide/svelte";
	import { formatMoney } from "$lib/money";
	import { Button, Loading } from "$lib/ui";
	import { useShell } from "../shell.svelte";
	import { formatDate, localToday, rangeText } from "../invoices/format";
	import SendManyDialog from "../invoices/SendManyDialog.svelte";
	import BillDialog from "../schedules/BillDialog.svelte";
	import { periodWord } from "../schedules/draft";
	import YearChart from "./YearChart.svelte";
	import ConflictDialog from "./ConflictDialog.svelte";

	let data = $state<Dashboard | null>(lastList.dashboard);
	let error = $state("");
	let notice = $state("");
	let billing = $state<ScheduleCard | null>(null);
	let billOpen = $state(false);
	let comparing = $state<Conflict | null>(null);
	let compareOpen = $state(false);
	let sending = $state(false);
	const shell = useShell();
	const today = localToday();

	async function refresh() {
		try {
			data = lastList.dashboard = await commands.dashboard();
			error = "";
		} catch (e) {
			error = errorText(e);
		}
	}
	onMount(refresh);
	onMount(() =>
		onVaultChanged((paths) => {
			if (["invoices/", "schedules/", "clients/"].some((p) => touches(paths, p))) refresh();
		}),
	);

	const toBill = (c: ScheduleCard) => {
		const n = c.to_bill.length;
		return `${n} ${periodWord(c.cadence, n)}`;
	};
	const owedText = (n: number) => (n === 1 ? "1 invoice" : `${n} invoices`);
	const nothingToDo = $derived(
		data && !data.to_bill.length && !data.drafts.length && !data.late.length,
	);
	const empty = $derived(
		data && nothingToDo && !data.unpaid.length && !data.totals.length && !data.vat_limits.length,
	);
	/** "Last 12 months, 10 Dec 2025 to 9 Dec 2026", "2026 so far" or "2025, last year", and what it
	 * counts. */
	const windowText = (l: VatLimit) =>
		(l.window === "calendar-year"
			? `${l.to.slice(0, 4)} so far`
			: l.window === "previous-year"
				? `${l.from.slice(0, 4)}, last year`
				: `Last ${l.months} months, ${formatDate(l.from)} to ${formatDate(l.to)}`) +
		(l.basis === "paid" ? ", payments received" : ", invoices supplied");
	/** "VAT threshold", with the company when there are several, and the limit's own name. */
	const limitTitle = (l: VatLimit, all: VatLimit[]) =>
		["VAT threshold", new Set(all.map((x) => x.company)).size > 1 ? l.name : null, l.label]
			.filter(Boolean)
			.join(", ");
	const percent = (bp: number) => `${Math.floor(bp / 100)} %`;

	function made(paths: string[]) {
		refresh();
		if (paths.length === 1 && shell) return shell.openInvoice(paths[0]);
		notice = `${paths.length} drafts made. They're under Drafts to send below.`;
	}
</script>

{#snippet invoices(id: string, title: string, list: Late[], when: (days: number) => string)}
	{#if list.length}
		<section aria-labelledby={id} class="flex flex-col gap-3">
			<h3 {id} class="font-semibold">{title}</h3>
			<ul class="flex flex-col gap-2">
				{#each list as l (l.card.path)}
					<li
						class="grid grid-cols-[minmax(0,1fr)_auto_auto] items-center gap-3 rounded-lg border border-border bg-card p-3 text-sm"
					>
						<span>
							<span class="font-medium">{l.card.number}</span>
							{l.card.client_name}
							<span class="block text-muted-foreground">
								Due {l.card.due_date ? formatDate(l.card.due_date) : ""}{l.card.period_start &&
								l.card.period_end
									? `, for ${rangeText(l.card.period_start, l.card.period_end)}`
									: ""}
							</span>
						</span>
						<span class="text-right tabular-nums">
							{formatMoney(l.card.owed ?? 0, l.card.currency)}
							<span class="block {id === 'late' ? 'text-destructive' : 'text-muted-foreground'}">
								{when(l.days ?? 0)}
							</span>
						</span>
						<Button variant="secondary" onclick={() => shell?.openInvoice(l.card.path)}>
							Open
						</Button>
					</li>
				{/each}
			</ul>
		</section>
	{/if}
{/snippet}

<div class="flex flex-col gap-content">
	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}
	{#if notice}
		<p role="status" class="rounded-md border border-border p-3 text-sm">{notice}</p>
	{/if}

	{#if data?.conflicts.length}
		<section
			aria-label="Sync conflicts"
			class="flex flex-col gap-3 rounded-lg border border-destructive/40 bg-card p-4"
		>
			<h2 class="flex items-center gap-2 font-semibold">
				<TriangleAlert class="size-4 text-destructive" aria-hidden="true" />Sync conflicts
			</h2>
			<p class="text-sm text-muted-foreground">
				A sync service kept two versions of {data.conflicts.length === 1
					? "this file"
					: "these files"}. Compare them and keep one.
			</p>
			<ul class="flex flex-col gap-2">
				{#each data.conflicts as c (c.copy)}
					<li class="flex flex-wrap items-center justify-between gap-3">
						<span class="font-mono text-sm break-all">{c.original}</span>
						<Button
							variant="secondary"
							aria-label="Compare {c.original}"
							onclick={() => {
								comparing = c;
								compareOpen = true;
							}}
						>
							Compare
						</Button>
					</li>
				{/each}
			</ul>
		</section>
	{/if}
	{#if data?.duplicate_numbers.length}
		<div
			role="alert"
			aria-label="Duplicate numbers"
			class="flex flex-col gap-1 rounded-lg border border-destructive/40 p-4 text-sm"
		>
			<p class="font-semibold">Two invoices with one number</p>
			{#each data.duplicate_numbers as d (d.company + d.number)}
				<p>{d.number} is on {d.paths.length} invoices: {d.paths.join(", ")}.</p>
			{/each}
			<p class="text-muted-foreground">
				Cancel one, or correct its file if the number was typed by hand.
			</p>
		</div>
	{/if}

	{#if !data}
		{#if !error}<Loading />{/if}
	{:else if empty}
		<div class="flex flex-col items-start gap-4">
			<p class="max-w-prose text-sm text-muted-foreground">
				Once you send invoices, this is where you see who owes you what, what's overdue, and how the
				year is going. Weeks to bill and drafts to send show up here too.
			</p>
			<Button onclick={() => shell?.go("invoices")}>Open Invoices</Button>
		</div>
	{:else}
		{#each data.totals as t (t.currency)}
			<section aria-label="Numbers in {t.currency}">
				<dl class="grid grid-cols-2 gap-3 md:grid-cols-4">
					{#each [["Outstanding", t.open], ["Overdue", t.overdue], [`Invoiced in ${data.year}`, t.billed], [`Received in ${data.year}`, t.received]] as [label, value] (label)}
						<div class="rounded-lg border border-border bg-card p-4">
							<dt class="text-sm text-muted-foreground">{label}</dt>
							<dd
								class="mt-1 text-2xl font-semibold tabular-nums {label === 'Overdue' &&
								Number(value) > 0
									? 'text-destructive'
									: ''}"
							>
								{formatMoney(Number(value), t.currency)}
							</dd>
						</div>
					{/each}
				</dl>
			</section>
		{/each}

		{#each data.vat_limits as l, i (`${l.company}-${i}`)}
			{@const title = limitTitle(l, data.vat_limits)}
			<section
				aria-label={title}
				class="flex flex-col gap-3 rounded-lg border border-border bg-card p-4"
			>
				<div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
					<h3 class="font-semibold">{title}</h3>
					<p class="text-sm text-muted-foreground">{windowText(l)}</p>
				</div>
				<p class="flex flex-wrap items-baseline gap-x-2">
					<span class="text-2xl font-semibold tabular-nums">
						{formatMoney(Number(l.counted), l.currency)}
					</span>
					<span class="text-sm text-muted-foreground">
						of {formatMoney(Number(l.amount), l.currency)}, {percent(Number(l.share_bp))}
					</span>
				</p>
				<div
					role="meter"
					aria-label="{title}: share used"
					aria-valuemin={0}
					aria-valuemax={10000}
					aria-valuenow={Number(l.share_bp)}
					aria-valuetext={percent(Number(l.share_bp))}
					class="h-2 overflow-hidden rounded-full bg-muted"
				>
					<div
						class="h-full rounded-full {l.level === 'over' ? 'bg-destructive' : 'bg-foreground'}"
						style="width: {Math.min(100, Number(l.share_bp) / 100)}%"
					></div>
				</div>
				{#if l.level === "over"}
					<p role="alert" class="flex items-start gap-2 text-sm font-medium text-destructive">
						<TriangleAlert class="mt-0.5 size-4 shrink-0" aria-hidden="true" />
						Over the threshold. You may need to register for VAT. Check with your accountant.
					</p>
				{:else if l.level === "near"}
					<p role="status" class="flex items-start gap-2 text-sm font-medium">
						<TriangleAlert class="mt-0.5 size-4 shrink-0" aria-hidden="true" />
						Near the limit: {formatMoney(Number(l.amount) - Number(l.counted), l.currency)} left.
					</p>
				{/if}
				{#if l.not_counted_invoices > 0}
					<p class="text-sm text-muted-foreground">
						Not counted: {l.not_counted_invoices}
						{l.not_counted_invoices === 1 ? "invoice" : "invoices"} whose tax doesn't count, like services
						abroad.
					</p>
				{/if}
				{#each l.other_currencies as o (o.currency)}
					<p class="text-sm text-muted-foreground">
						Not in the total: {formatMoney(Number(o.counted), o.currency)} on {o.invoices}
						{o.invoices === 1 ? "invoice" : "invoices"} in {o.currency}, not converted to {l.currency}.
					</p>
				{/each}
				{#if l.missing.length}
					{@const byCurrency = [...new Set(l.missing.map((m) => m.currency))].join(" and ")}
					<p class="text-sm text-muted-foreground">
						Not in the total: {l.missing.length}
						{l.missing.length === 1 ? "payment" : "payments"} in {byCurrency} without what arrived in
						{l.currency}. Add it from the invoice's payments.
					</p>
					<ul class="flex flex-col gap-2">
						{#each l.missing as m, j (`${m.path}-${j}`)}
							<li class="flex flex-wrap items-center justify-between gap-3 text-sm">
								<span>
									<span class="font-medium">{m.number}</span>
									<span class="text-muted-foreground">
										{formatMoney(Number(m.amount), m.currency)} paid {formatDate(m.date)}
									</span>
								</span>
								<Button
									variant="secondary"
									aria-label="Open {m.number}"
									onclick={() => shell?.openInvoice(m.path)}
								>
									Open
								</Button>
							</li>
						{/each}
					</ul>
				{/if}
			</section>
		{/each}

		{#if nothingToDo}
			<p class="text-sm text-muted-foreground">
				Nothing to bill, send or follow up. All caught up.
			</p>
		{/if}
		{#if data.to_bill.length || data.drafts.length}
			<section aria-labelledby="todo" class="flex flex-col gap-3">
				<h3 id="todo" class="font-semibold">To do</h3>
				<ul class="flex flex-col gap-2">
					{#each data.to_bill as c (c.slug)}
						<li
							class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border bg-card p-3 text-sm"
						>
							<span><span class="font-medium">{c.name}</span>: {toBill(c)} to bill</span>
							<Button
								variant="secondary"
								onclick={() => {
									billing = c;
									billOpen = true;
								}}
							>
								Bill {toBill(c)}
							</Button>
						</li>
					{/each}
					{#if data.drafts.length}
						<li
							class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border bg-card p-3 text-sm"
						>
							<span>
								<span class="font-medium">Drafts to send</span>: {data.drafts.length === 1
									? "1 draft"
									: `${data.drafts.length} drafts`}, {formatMoney(
									data.drafts.reduce((s, d) => s + (d.total ?? 0), 0),
									data.drafts[0].currency,
								)}{new Set(data.drafts.map((d) => d.currency)).size > 1 ? " and more" : ""}
							</span>
							<span class="flex gap-2">
								<Button variant="secondary" onclick={() => shell?.go("invoices")}>
									Open Invoices
								</Button>
								<Button variant="secondary" onclick={() => (sending = true)}>Send drafts</Button>
							</span>
						</li>
					{/if}
				</ul>
			</section>
		{/if}

		{@render invoices("late", "Overdue", data.late, (d) =>
			d === 1 ? "1 day overdue" : `${d} days overdue`,
		)}
		{@render invoices("soon", "Due soon", data.due_soon, (d) =>
			d === 0 ? "Due today" : d === 1 ? "Due tomorrow" : `Due in ${d} days`,
		)}

		{#if data.unpaid.length}
			<section aria-labelledby="owed" class="flex flex-col gap-3">
				<h3 id="owed" class="font-semibold">Outstanding by client</h3>
				<table class="w-full text-sm">
					<thead class="text-left text-muted-foreground">
						<tr>
							<th class="py-1.5 font-normal">Client</th>
							<th class="py-1.5 font-normal">Invoices</th>
							<th class="py-1.5 text-right font-normal">Outstanding</th>
							<th class="py-1.5 text-right font-normal">Overdue</th>
						</tr>
					</thead>
					<tbody class="tabular-nums">
						{#each data.unpaid as u (u.client_name + u.currency)}
							<tr class="border-t border-border">
								<td class="py-2 font-medium">{u.client_name}</td>
								<td class="py-2">{owedText(u.count)}</td>
								<td class="py-2 text-right">{formatMoney(u.owed ?? 0, u.currency)}</td>
								<td
									class="py-2 text-right {u.overdue ? 'text-destructive' : 'text-muted-foreground'}"
								>
									{u.overdue ? formatMoney(u.overdue ?? 0, u.currency) : "None"}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</section>
		{/if}
		{#each data.totals as t (t.currency)}
			<YearChart totals={t} year={data.year} {today} />
		{/each}
	{/if}
</div>

{#if data}
	<SendManyDialog
		bind:open={sending}
		drafts={data.drafts}
		onsent={() => {
			notice = "";
			refresh();
		}}
	/>
{/if}
{#if comparing}
	<ConflictDialog bind:open={compareOpen} conflict={comparing} onresolved={refresh} />
{/if}
{#if billing}
	<BillDialog bind:open={billOpen} card={billing} onmade={made} />
{/if}
