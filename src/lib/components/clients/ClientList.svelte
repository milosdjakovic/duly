<!--
  ClientList: the user's clients as cards (finding one is the command palette's job, ⌘O). Each card shows the country and
  currency so similar names can be told apart; a file that can't be read shows its problem and
  "Show in Finder" instead. Empty: one sentence and "New client".
-->
<script lang="ts">
	import type { ClientCard } from "$lib/api";
	import { FilePlus, FileText, FolderOpen, Pencil } from "@lucide/svelte";
	import { Button } from "$lib/ui";
	import PaneHelp from "../record/PaneHelp.svelte";
	import { countryName } from "$lib/data/countries";
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";
	import { revealLabel } from "../record/reveal";

	let {
		cards,
		onopen,
		onadd,
		onreveal,
		onnewinvoice,
		onstatement,
	}: {
		cards: ClientCard[];
		onopen: (slug: string) => void;
		onadd: () => void;
		onreveal: (slug: string) => void;
		/** Makes a draft invoice for this client and opens it. */
		onnewinvoice: (slug: string) => void;
		/** Saves what this client still owes as a PDF (#9). */
		onstatement: (slug: string) => void;
	} = $props();

	const place = (c: ClientCard) =>
		[c.country ? countryName(c.country) : "", c.currency ?? ""].filter(Boolean).join(" · ");
</script>

<PaneHelp
	about="About clients"
	text="A client is someone you invoice. It holds their name, address and tax numbers, who gets the invoice email, and anything that differs from your usual invoices."
/>
{#if cards.length === 0}
	<div class="flex flex-col items-start gap-4">
		<p class="text-sm text-muted-foreground">No clients yet.</p>
		<Button onclick={onadd}>New client</Button>
	</div>
{:else}
	<RecordRows label="Clients" columns="minmax(0,2fr) minmax(0,1.5fr) minmax(0,1.5fr)">
		{#each cards as card (card.slug)}
			{#if card.problem}
				<RecordRow
					name={card.name}
					main={{ label: revealLabel, icon: FolderOpen, onclick: () => onreveal(card.slug) }}
				>
					<span class="clip-end font-medium">{card.name}</span>
					<span class="col-span-2 flex min-w-0 flex-col gap-0.5">
						<span class="text-destructive">
							Can't be read{card.problem.line ? ` (line ${card.problem.line})` : ""}: {card.problem
								.message}
						</span>
						<span class="clip-end text-xs text-muted-foreground">{card.problem.path}</span>
					</span>
				</RecordRow>
			{:else}
				<RecordRow
					name={card.name}
					main={{ label: "Edit", icon: Pencil, onclick: () => onopen(card.slug) }}
					more={[
						{ label: "New invoice", icon: FilePlus, onselect: () => onnewinvoice(card.slug) },
						{ label: "Statement PDF", icon: FileText, onselect: () => onstatement(card.slug) },
						{ label: revealLabel, icon: FolderOpen, onselect: () => onreveal(card.slug) },
					]}
				>
					<span class="clip-end font-medium">{card.name}</span>
					<span class="clip-end text-muted-foreground">{place(card)}</span>
					<span class="flex min-w-0 flex-wrap gap-1.5">
						{#each card.tags as tag, i (i)}
							<span
								class="rounded-full border border-border px-2 py-0.5 text-xs text-muted-foreground"
							>
								{tag}
							</span>
						{/each}
					</span>
				</RecordRow>
			{/if}
		{/each}
	</RecordRows>
{/if}
