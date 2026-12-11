<!--
  CompanyList: the user's companies as cards, the default one tagged; the cog opens one
  (make another the default there). A file that can't be read
  shows its problem and "Show in Finder" instead (it can't be opened until fixed). Empty: one
  sentence and "New company".
-->
<script lang="ts">
	import type { CompanyCard } from "$lib/api";
	import { FolderOpen, Pencil, Star } from "@lucide/svelte";
	import { Button } from "$lib/ui";
	import PaneHelp from "../record/PaneHelp.svelte";
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";
	import { revealLabel } from "../record/reveal";

	let {
		cards,
		onopen,
		onadd,
		onreveal,
		onmakedefault,
	}: {
		cards: CompanyCard[];
		onopen: (slug: string) => void;
		onadd: () => void;
		onreveal: (slug: string) => void;
		onmakedefault: (slug: string) => void;
	} = $props();

</script>

<PaneHelp about="About companies" text="A company is a business you invoice from. It holds the name, address, tax and registration numbers, bank accounts, and how its invoices are numbered." />
{#if cards.length === 0}
	<div class="flex flex-col items-start gap-4">
		<p class="text-sm text-muted-foreground">No companies yet.</p>
		<Button onclick={onadd}>New company</Button>
	</div>
{:else}
	<RecordRows label="Companies" columns="minmax(0,2fr) minmax(0,1.5fr) minmax(0,1fr)">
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
						{
							label: "Make default",
							icon: Star,
							disabled: card.is_default,
							onselect: () => onmakedefault(card.slug),
						},
						{ label: revealLabel, icon: FolderOpen, onselect: () => onreveal(card.slug) },
					]}
				>
					<span class="clip-end font-medium">{card.name}</span>
					<span class="clip-end text-muted-foreground">{card.display_name ?? ""}</span>
					<span>
						{#if card.is_default}
							<span
								class="rounded-full border border-border px-2 py-0.5 text-xs text-muted-foreground"
							>
								Default
							</span>
						{/if}
					</span>
				</RecordRow>
			{/if}
		{/each}
	</RecordRows>
{/if}
