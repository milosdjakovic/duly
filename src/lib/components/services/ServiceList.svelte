<!--
  ServiceList: the price list as cards (finding one is the command palette's job, ⌘O). Each card shows the rate and unit, and
  how many clients have their own price. Empty: one sentence and "New service".
-->
<script lang="ts">
	import type { ServiceCard } from "$lib/api";
	import { formatMoney } from "$lib/money";
	import { Pencil } from "@lucide/svelte";
	import { Button } from "$lib/ui";
	import PaneHelp from "../record/PaneHelp.svelte";
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";

	let {
		cards,
		onopen,
		onadd,
	}: {
		cards: ServiceCard[];
		onopen: (slug: string) => void;
		onadd: () => void;
	} = $props();


	const price = (c: ServiceCard) =>
		c.rate != null
			? `${formatMoney(c.rate, c.currency)}${c.unit ? ` per ${c.unit}` : ""}`
			: c.unit
				? `Per ${c.unit}, price typed on each line`
				: "Price typed on each line";

	const ownPrices = (n: number) =>
		`${n} ${n === 1 ? "client has" : "clients have"} their own price`;

</script>

<PaneHelp about="About services" text="A service is something you invoice for, like Software development per week. It holds your usual price and the text on the invoice line. A client can have their own price." />
{#if cards.length === 0}
	<div class="flex flex-col items-start gap-4">
		<p class="text-sm text-muted-foreground">No services yet.</p>
		<Button onclick={onadd}>New service</Button>
	</div>
{:else}
	<RecordRows label="Services" columns="minmax(0,2fr) minmax(0,2fr) minmax(0,1.5fr)">
		{#each cards as card (card.slug)}
			<RecordRow
				name={card.name}
				main={{ label: "Edit", icon: Pencil, onclick: () => onopen(card.slug) }}
			>
				<span class="clip-end font-medium">{card.name}</span>
				<span>{price(card)}</span>
				<span class="clip-end text-muted-foreground">
					{card.client_prices ? ownPrices(card.client_prices) : ""}
				</span>
			</RecordRow>
		{/each}
	</RecordRows>
{/if}
