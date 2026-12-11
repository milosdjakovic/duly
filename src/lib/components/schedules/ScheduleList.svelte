<!--
  ScheduleList: one row per schedule: its name, what it has to bill, and the actions (Bill N weeks,
  Make the next one now, Bill a range, Edit). Empty: what a schedule is, and "New schedule".
-->
<script lang="ts">
	import type { ScheduleCard } from "$lib/api";
	import { Pencil } from "@lucide/svelte";
	import { Button } from "$lib/ui";
	import PaneHelp from "../record/PaneHelp.svelte";
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";
	import { CADENCES, periodText, periodWord } from "./draft";

	let {
		cards,
		onopen,
		onadd,
		onbill,
		onrange,
		onnext,
	}: {
		cards: ScheduleCard[];
		onopen: (slug: string) => void;
		onadd: () => void;
		onbill: (c: ScheduleCard) => void;
		onrange: (c: ScheduleCard) => void;
		onnext: (c: ScheduleCard) => void;
	} = $props();


	const how = (c: ScheduleCard) => CADENCES.find((x) => x.value === c.cadence)?.label ?? c.cadence;
	function progress(c: ScheduleCard): string {
		if (c.problem) return c.problem;
		if (c.cadence === "none") return "Made when you want one";
		if (!c.active) return "Paused";
		const n = c.to_bill.length;
		if (n) return `${n} ${periodWord(c.cadence, n)} to bill`;
		return c.next ? `Next: ${periodText(c.next)}` : "Up to date";
	}
</script>

<PaneHelp about="About schedules" text="A schedule is an invoice you make again and again, with its client, lines and how often. The app shows the weeks or months not invoiced yet and makes a draft for each, ready to check and send. It also works for an invoice you only make now and then." />
{#if cards.length === 0}
	<div class="flex flex-col items-start gap-4">
		<p class="text-sm text-muted-foreground">No schedules yet.</p>
		<Button onclick={onadd}>New schedule</Button>
	</div>
{:else}
	<RecordRows label="Schedules" columns="minmax(0,2fr) minmax(0,1.2fr) minmax(0,1.6fr) auto">
		{#each cards as c (c.slug)}
			<RecordRow
				name={c.name}
				main={{ label: "Edit", icon: Pencil, onclick: () => onopen(c.slug) }}
				more={c.problem
					? []
					: c.cadence === "none"
						? [{ label: "Make one now", onselect: () => onnext(c) }]
						: [
								{ label: "Make the next one now", onselect: () => onnext(c) },
								{ label: "Bill a range", onselect: () => onrange(c) },
							]}
			>
				<span class="font-medium break-words">{c.name}</span>
				<span class="text-muted-foreground">{how(c)}</span>
				<span
					class={c.problem
						? "text-destructive"
						: c.to_bill.length
							? "font-medium"
							: "text-muted-foreground"}
				>
					{progress(c)}
				</span>
				<span>
					{#if c.to_bill.length && !c.problem}
						<Button variant="secondary" onclick={() => onbill(c)}>
							{`Bill ${c.to_bill.length} ${periodWord(c.cadence, c.to_bill.length)}`}
						</Button>
					{/if}
				</span>
			</RecordRow>
		{/each}
	</RecordRows>
{/if}
