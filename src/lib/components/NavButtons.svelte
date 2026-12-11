<!--
  NavButtons: back and forward through the places visited (history.svelte.ts), as one pill in the
  top bar. Each button moves one place on a click and lists the places that way when held
  (NavSide). ⌘[ and ⌘] are handled by AppShell.
-->
<script lang="ts">
	import type { Component } from "svelte";
	import { ButtonGroup } from "$lib/ui";
	import type { History } from "./history.svelte";
	import NavSide from "./NavSide.svelte";

	let {
		history,
		icons,
		onmove,
	}: {
		history: History;
		/** Each section's icon, for the lists. */
		icons: Record<string, Component>;
		/** Moves that many places (negative: back). */
		onmove: (steps: number) => void;
	} = $props();

	let group = $state<HTMLElement | null>(null);
</script>

<ButtonGroup label="History" bind:ref={group}>
	<NavSide way={-1} places={history.list(-1)} {icons} {onmove} anchor={group} />
	<NavSide way={1} places={history.list(1)} {icons} {onmove} anchor={group} />
</ButtonGroup>
