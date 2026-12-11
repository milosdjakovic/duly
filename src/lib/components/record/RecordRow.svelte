<!--
  RecordRow: one record in RecordRows. The row itself is still (clicking it does nothing); on the
  right are the main action and, before it, the other ones: one shows as a button, more go into a
  ⋮ menu. The cells are the children, one element per column.
  <RecordRow name="Example Ltd" main={{ label: "Edit", icon: Pencil, onclick: open }}
    more={[{ label: "Show in Finder", onselect: reveal }]}>
    <span>Example Ltd</span><span>Germany</span>
  </RecordRow>
-->
<script lang="ts" module>
	import type { Component } from "svelte";

	export type RowAction = { label: string; icon?: Component; onclick: () => void };
</script>

<script lang="ts">
	import type { Snippet } from "svelte";
	import { Button, Menu, type MenuItem } from "$lib/ui";

	let {
		name,
		main,
		more = [],
		children,
	}: {
		/** What the row is, for screen readers: "Edit Example Ltd", "More for Example Ltd". */
		name: string;
		main: RowAction;
		more?: MenuItem[];
		children: Snippet;
	} = $props();
	const one = $derived(more.length === 1 ? more[0] : null);
</script>

<li
	class="col-span-full grid grid-cols-subgrid items-center rounded-field border border-border bg-card px-4 py-3 text-sm"
	aria-label={name}
>
	{@render children()}
	<span class="flex items-center justify-end gap-2">
		{#if one}
			<Button variant="tertiary" aria-label="{one.label}: {name}" onclick={one.onselect}>
				{#if one.icon}<one.icon aria-hidden="true" />{/if}
				{one.label}
			</Button>
		{:else if more.length}
			<Menu label="More for {name}" items={more} />
		{/if}
		<!-- One width for Edit and View, so the actions before them line up across rows. -->
		<Button
			variant="secondary"
			class="min-w-21 justify-center"
			aria-label="{main.label} {name}"
			onclick={main.onclick}
		>
			{#if main.icon}<main.icon aria-hidden="true" />{/if}
			{main.label}
		</Button>
	</span>
</li>
