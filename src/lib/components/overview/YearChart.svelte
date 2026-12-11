<!--
  YearChart: billed and received per month for one currency, as pairs of bars from January to now.
  Hovering a month shows its two amounts; "Show as a table" lists them all (and is what a screen
  reader reads: each month also has its amounts as its label).
  <YearChart totals={t} year={2026} today="2026-12-09" />
-->
<script lang="ts">
	import type { YearTotals } from "$lib/api";
	import { formatMoney } from "$lib/money";
	import { Button } from "$lib/ui";
	import { MONTHS, byMonth, heights, monthsShown } from "./chart";

	let { totals, year, today }: { totals: YearTotals; year: number; today: string } = $props();

	let table = $state(false);
	const months = $derived(monthsShown(year, today));
	const bars = $derived(heights(totals, months));
	const amounts = $derived(byMonth(totals, months));
	const money = (n: number) => formatMoney(n, totals.currency);
	const said = (i: number) =>
		`${MONTHS[i]}: invoiced ${money(amounts.billed[i])}, received ${money(amounts.received[i])}`;
	// A bar that isn't zero is at least 2 px, so a small month still shows.
	const h = (share: number) => (share > 0 ? `max(2px, ${share * 100}%)` : "0");
</script>

<figure class="flex flex-col gap-3">
	<figcaption class="flex flex-wrap items-center justify-between gap-3 text-sm">
		<span class="font-medium">Month by month, {year}</span>
		<span class="flex items-center gap-4 text-muted-foreground">
			<span class="flex items-center gap-1.5">
				<span class="size-2.5 rounded-sm bg-chart-billed"></span>Invoiced
			</span>
			<span class="flex items-center gap-1.5">
				<span class="size-2.5 rounded-sm bg-chart-received"></span>Received
			</span>
			<Button variant="tertiary" onclick={() => (table = !table)}>
				{table ? "Show as a chart" : "Show as a table"}
			</Button>
		</span>
	</figcaption>
	{#if table}
		<table class="w-full text-sm">
			<thead class="text-left text-muted-foreground">
				<tr>
					<th class="py-1 font-normal">Month</th><th class="py-1 text-right font-normal">
						Invoiced
					</th><th class="py-1 text-right font-normal">Received</th>
				</tr>
			</thead>
			<tbody class="tabular-nums">
				{#each amounts.billed as billed, i (i)}
					<tr class="border-t border-border">
						<td class="py-1">{MONTHS[i]}</td>
						<td class="py-1 text-right">{money(billed)}</td>
						<td class="py-1 text-right">{money(amounts.received[i])}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{:else}
		<ul aria-label="Months" class="flex h-40 items-end gap-1 border-b border-border">
			{#each bars as b, i (i)}
				<li class="group relative flex h-full flex-1 flex-col justify-end" aria-label={said(i)}>
					<span
						class="flex h-full items-end justify-center gap-0.5 px-0.5 group-hover:bg-muted/60 rounded-t-md"
					>
						<span class="w-full max-w-3 rounded-t-[4px] bg-chart-billed" style:height={h(b.billed)}
						></span>
						<span
							class="w-full max-w-3 rounded-t-[4px] bg-chart-received"
							style:height={h(b.received)}
						></span>
					</span>
					<span
						role="tooltip"
						class="pointer-events-none absolute bottom-full z-10 mb-1 hidden w-max {i < 2
							? 'left-0'
							: i > bars.length - 3
								? 'right-0'
								: 'left-1/2 -translate-x-1/2'} rounded-md border border-border bg-popover px-2 py-1 text-xs text-popover-foreground shadow-md group-hover:block"
					>
						<span class="block font-medium">{MONTHS[i]}</span>
						<span class="block tabular-nums">Billed {money(amounts.billed[i])}</span>
						<span class="block tabular-nums">Received {money(amounts.received[i])}</span>
					</span>
				</li>
			{/each}
		</ul>
		<div aria-hidden="true" class="flex gap-1 text-center text-xs text-muted-foreground">
			{#each MONTHS.slice(0, months) as name (name)}<span class="flex-1">
					{name.slice(0, 3)}
				</span>{/each}
		</div>
	{/if}
</figure>
