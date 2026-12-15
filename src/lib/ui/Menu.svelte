<!--
  Menu: a few actions behind one button. Vendor: shadcn-svelte dropdown-menu (Bits UI).
  The default trigger is a round ⋮ icon button; `label` names it for screen readers. `trigger`
  draws another one from the props it gets (leave out `onpointerdown` to open it yourself, e.g. on
  a long press, through the bindable `open`).
  <Menu label="More for Example Ltd" items={[
    { label: "Show in Finder", icon: FolderOpen, onselect: reveal },
    { label: "Delete", danger: true, onselect: askDelete },
  ]} />
-->
<script lang="ts" module>
	import type { Component, Snippet } from "svelte";

	export type MenuItem = {
		label: string;
		/** A Lucide icon component, shown before the label. */
		icon?: Component;
		/** Removes or discards something: shown in the destructive color. */
		danger?: boolean;
		disabled?: boolean;
		onselect: () => void;
	};
</script>

<script lang="ts">
	import { EllipsisVertical } from "@lucide/svelte";
	import * as Vendor from "./vendor/dropdown-menu/index.js";
	import Button from "./Button.svelte";
	import ClipMiddle from "./ClipMiddle.svelte";
	import { EDGE_GAP } from "./floating";

	let {
		items,
		label,
		align = "start",
		open = $bindable(false),
		trigger,
		anchor,
		class: className = "",
	}: {
		items: MenuItem[];
		/** The trigger's accessible name, e.g. "More for Example Ltd". */
		label: string;
		/** Which edge of the trigger the menu lines up with. */
		align?: "start" | "end";
		open?: boolean;
		/** Draws the trigger instead of the ⋮ button, spreading the props it is given. */
		trigger?: Snippet<[Record<string, unknown>]>;
		/** Opens the menu under this element instead of the trigger, e.g. a whole button group. */
		anchor?: HTMLElement | null;
		class?: string;
	} = $props();
</script>

<Vendor.Root bind:open>
	<Vendor.Trigger>
		{#snippet child({ props })}
			{#if trigger}{@render trigger(props)}{:else}<Button
					{...props}
					icon
					variant="tertiary"
					aria-label={label}
					class={className}
				>
					<EllipsisVertical />
				</Button>{/if}
		{/snippet}
	</Vendor.Trigger>
	<!-- Never closer than the pane's gap to the window's edge, never taller than 22rem (a long
	     list scrolls) and never wider than 24rem: a long label is cut in its middle (ClipMiddle). -->
	<Vendor.Content
		{align}
		customAnchor={anchor ?? null}
		collisionPadding={EDGE_GAP}
		class="max-h-[min(var(--bits-dropdown-menu-content-available-height),22rem)] max-w-[24rem]"
	>
		{#each items as item, i (i)}
			<Vendor.Item
				variant={item.danger ? "destructive" : "default"}
				disabled={item.disabled}
				onSelect={item.onselect}
			>
				{#if item.icon}<item.icon aria-hidden="true" />{/if}
				<ClipMiddle text={item.label} />
			</Vendor.Item>
		{/each}
	</Vendor.Content>
</Vendor.Root>
