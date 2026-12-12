<!--
  PlaceholderButton: "Placeholder" at a field's label (F044). Opens a searchable, scrollable list;
  a pick goes to `onpick`. Used by Input and Textarea through their `placeholders` prop, not by
  screens.
  <PlaceholderButton items={placeholders} field="Subject" onpick={(key) => insert(key)} />
-->
<script lang="ts">
	import { Plus } from "@lucide/svelte";
	import { EDGE_GAP } from "./floating";
	import { matchPlaceholders, type PlaceholderOption } from "./placeholders.svelte";
	import * as Popover from "./vendor/popover/index.js";
	import * as Command from "./vendor/command/index.js";

	let {
		items,
		field,
		disabled = false,
		onpick,
	}: {
		items: PlaceholderOption[];
		/** The field's label, for the button's name. */
		field?: string;
		disabled?: boolean;
		onpick: (key: string) => void;
	} = $props();

	let open = $state(false);
	let search = $state("");
	const matches = $derived(matchPlaceholders(items, search.trim()));

	function pick(key: string) {
		open = false;
		search = "";
		onpick(key);
	}
</script>

<Popover.Root bind:open>
	<Popover.Trigger
		{disabled}
		aria-label={field ? `Add a placeholder to ${field}` : "Add a placeholder"}
		class="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-xs font-medium text-muted-foreground outline-none hover:bg-control-hover hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 disabled:opacity-50"
	>
		Placeholder<Plus class="size-3.5" aria-hidden="true" />
	</Popover.Trigger>
	<Popover.Content
		class="w-80 p-0"
		align="start"
		collisionPadding={EDGE_GAP}
		onCloseAutoFocus={(e) => e.preventDefault()}
	>
		<Command.Root shouldFilter={false} label="Placeholders">
			<Command.Input placeholder="Search placeholders" autocomplete="off" bind:value={search} />
			{#if matches.length}
				<Command.List class="max-h-72">
					{#each matches as item (item.key)}
						<Command.Item value={item.key} onSelect={() => pick(item.key)}>
							<span class="min-w-0 font-mono text-xs break-all">{`{{${item.key}}}`}</span>
							{#if item.example}<span class="ml-auto pl-2 text-right text-xs text-muted-foreground">
									{item.example}
								</span>{/if}
						</Command.Item>
					{/each}
				</Command.List>
			{:else}
				<p class="py-4 text-center text-sm text-muted-foreground">No match.</p>
			{/if}
			<p class="border-t border-border px-3 py-2 text-xs text-muted-foreground">
				Or type / in the field.
			</p>
		</Command.Root>
	</Popover.Content>
</Popover.Root>
