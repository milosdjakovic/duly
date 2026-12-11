<!--
  BillDialog: which periods of a schedule to make invoices for. "To bill" lists the periods over
  and not billed yet, all ticked; "A range" lists the periods starting between two days I choose.
  Makes drafts only; nothing is sent. A line whose quantity is asked gets a field per period; one
  left empty makes the line without a quantity, to fill in on the draft.
  <BillDialog bind:open card={c} onmade={(paths) => show(paths)} />
-->
<script lang="ts">
	import { commands, errorText, type PeriodView, type ScheduleCard } from "$lib/api";
	import { Button, Checkbox, Dialog, Input } from "$lib/ui";
	import { localToday } from "../invoices/format";
	import { periodText, periodWord } from "./draft";

	let {
		open = $bindable(false),
		card,
		range = false,
		only,
		onmade,
	}: {
		open?: boolean;
		card: ScheduleCard;
		/** Start with a range to choose instead of the periods to bill. */
		range?: boolean;
		/** Just these periods, instead of the ones to bill. */
		only?: PeriodView[];
		onmade: (paths: string[]) => void;
	} = $props();

	let periods = $state<PeriodView[]>([]);
	let ticked = $state<Record<string, boolean>>({});
	/** Per period start, the text typed for each asked line. */
	let asked = $state<Record<string, string[]>>({});
	let from = $state("");
	let to = $state("");
	let busy = $state(false);
	let error = $state("");

	const chosen = $derived(periods.filter((p) => ticked[p.start]).map((p) => p.start));
	const word = (n: number) => periodWord(card.cadence, n);

	$effect(() => {
		if (!open) return;
		error = "";
		if (range) {
			periods = [];
			from = "";
			to = localToday();
		} else {
			show(only ?? card.to_bill);
		}
	});

	function show(list: PeriodView[]) {
		periods = list;
		ticked = Object.fromEntries(list.map((p) => [p.start, true]));
		asked = Object.fromEntries(list.map((p) => [p.start, card.asks.map(() => "")]));
	}

	async function find() {
		error = "";
		if (!from || !to) return;
		try {
			show(await commands.schedulePeriods(card.slug, from, to));
			if (!periods.length) error = `No ${word(1)} starts between those days.`;
		} catch (e) {
			error = errorText(e);
		}
	}

	/** A typed quantity, or null when empty or not a number. */
	function number(text: string): number | null {
		const n = Number(text.trim().replace(",", "."));
		return text.trim() && Number.isFinite(n) ? n : null;
	}

	async function make() {
		busy = true;
		error = "";
		try {
			const quantities = card.asks.length
				? Object.fromEntries(chosen.map((s) => [s, (asked[s] ?? []).map(number)]))
				: {};
			const paths = await commands.generateInvoices(card.slug, chosen, quantities);
			open = false;
			onmade(paths);
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog
	bind:open
	class="sm:max-w-xl"
	title={range ? `Bill a range for ${card.client_name}` : `Bill ${card.client_name}`}
	description={range
		? `Every ${word(1)} starting between these days gets an invoice, even ones billed before.`
		: `The ${word(2)} not billed yet. Each becomes a draft to check before sending.`}
>
	{#if range}
		<div class="flex flex-wrap items-end gap-3">
			<Input label="From" type="date" bind:value={from} onchange={find} />
			<Input label="To" type="date" bind:value={to} onchange={find} />
		</div>
	{/if}
	{#if periods.length}
		<ul aria-label="Periods to bill" class="flex max-h-80 flex-col gap-2 overflow-auto">
			{#each periods as p (p.start)}
				<li class="flex flex-wrap items-center gap-x-4 gap-y-2">
					<Checkbox label={periodText(p)} bind:checked={ticked[p.start]} />
					{#each card.asks as ask, i (i)}
						<div class="flex items-center gap-2 text-sm">
							<span class="text-muted-foreground">{ask}</span>
							<div class="w-24">
								<Input
									aria-label="{ask}, {periodText(p)}"
									bind:value={asked[p.start][i]}
									placeholder="Quantity"
									inputmode="decimal"
									disabled={!ticked[p.start]}
								/>
							</div>
						</div>
					{/each}
				</li>
			{/each}
		</ul>
	{:else if !range}
		<p class="text-sm text-muted-foreground">
			Nothing to bill: every {word(1)} so far has an invoice.
		</p>
	{/if}
	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
	{#snippet footer()}
		<Button onclick={make} disabled={busy || chosen.length === 0}>
			{`Make ${chosen.length} ${chosen.length === 1 ? "draft" : "drafts"}`}
		</Button>
	{/snippet}
</Dialog>
