<!--
  PlaceholderList: the list "/" opens in a field (F044), at the "/" like an editor's autocomplete:
  under its line, starting where it is. The field keeps the focus and drives it through a
  SlashPicker; this only shows it. Used by Input and Textarea.
  <PlaceholderList picker={slash} anchor={el} id="{id}-placeholders" />
-->
<script lang="ts">
	import { caretRect } from "./caret";
	import { EDGE_GAP } from "./floating";
	import type { SlashPicker } from "./placeholders.svelte";
	import * as Popover from "./vendor/popover/index.js";

	let { picker, anchor, id }: { picker: SlashPicker; anchor: HTMLElement | null; id: string } =
		$props();

	// Measured whenever the list places itself, so it follows the field as it scrolls.
	const field = $derived(
		anchor instanceof HTMLInputElement || anchor instanceof HTMLTextAreaElement ? anchor : null,
	);
	const atSlash = $derived(
		field
			? { getBoundingClientRect: () => caretRect(field, Math.max(picker.at, 0)) }
			: anchor,
	);
</script>

{#if picker.open}
	<Popover.Root
		open
		onOpenChange={(o) => {
			if (!o) picker.close();
		}}
	>
		<Popover.Content
			customAnchor={atSlash}
			align="start"
			collisionPadding={EDGE_GAP}
			trapFocus={false}
			onOpenAutoFocus={(e) => e.preventDefault()}
			onCloseAutoFocus={(e) => e.preventDefault()}
			onInteractOutside={(e) => {
				if (e.target === anchor) e.preventDefault();
			}}
			class="w-80 gap-0 p-1"
		>
			<ul {id} role="listbox" aria-label="Placeholders" class="max-h-64 overflow-y-auto">
				{#each picker.matches as item, i (item.key)}
					<!-- The field keeps the focus and its keys drive the list, through aria-activedescendant. -->
					<!-- svelte-ignore a11y_click_events_have_key_events -->
					<li
						id="{id}-{i}"
						role="option"
						aria-selected={i === picker.active}
						class="flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 {i ===
						picker.active
							? 'bg-accent text-accent-foreground'
							: ''}"
						onpointerdown={(e) => e.preventDefault()}
						onpointerenter={() => (picker.active = i)}
						onclick={() => picker.pick(item.key)}
					>
						<span class="min-w-0 font-mono text-xs break-all">{`{{${item.key}}}`}</span>
						{#if item.example}<span class="ml-auto pl-2 text-right text-xs text-muted-foreground">
								{item.example}
							</span>{/if}
					</li>
				{/each}
			</ul>
		</Popover.Content>
	</Popover.Root>
{/if}
