<!--
  NavSide: one of the back and forward buttons (NavButtons). A click moves one place; holding it,
  right-clicking it or ArrowDown lists the places that way, nearest first, to jump to one.
-->
<script lang="ts">
	import type { Component } from "svelte";
	import { ChevronLeft, ChevronRight } from "@lucide/svelte";
	import { Button, Menu } from "$lib/ui";
	import type { Listed } from "./history.svelte";

	let {
		way,
		places,
		icons,
		onmove,
		anchor = null,
	}: {
		/** -1 back, 1 forward. */
		way: -1 | 1;
		/** The places that way, each once, nearest first (History.list). */
		places: Listed[];
		icons: Record<string, Component>;
		onmove: (steps: number) => void;
		/** The pill both buttons sit in: the list opens under it, the usual gap away. */
		anchor?: HTMLElement | null;
	} = $props();

	/** Handlers of Bits UI's trigger that would open the list on every press; ours replace them. */
	const OWN = ["onpointerdown", "onkeydown", "onclick"];
	/** The trigger's props minus those. A spread keeps the symbol-keyed attachment that anchors
	 *  the list to the button (Object.entries would drop it). */
	function without(props: Record<string | symbol, unknown>) {
		const rest = { ...props };
		for (const k of OWN) delete rest[k];
		return rest;
	}
	/** How long a press lasts before it lists the places instead of moving. */
	const HOLD_MS = 450;

	const name = $derived(way < 0 ? "Back" : "Forward");
	const Icon = $derived(way < 0 ? ChevronLeft : ChevronRight);
	let open = $state(false);
	let timer: ReturnType<typeof setTimeout> | null = null;
	let held = false;

	function press(e: PointerEvent) {
		if (e.button !== 0 || !places.length) return;
		held = false;
		timer = setTimeout(() => {
			held = true;
			open = true;
		}, HOLD_MS);
	}
	function release() {
		if (timer) clearTimeout(timer);
		timer = null;
	}
	function click() {
		if (held) {
			held = false;
			return;
		}
		onmove(way);
	}
</script>

<Menu
	label={name}
	align="start"
	bind:open
	{anchor}
	items={places.map(({ place, steps }) => ({
		label: place.label,
		icon: icons[place.section],
		onselect: () => onmove(steps),
	}))}
>
	{#snippet trigger(props)}
		{@const rest = without(props)}
		<Button
			{...rest}
			icon
			variant="tertiary"
			class="w-10"
			aria-label={name}
			title="{name} ({way < 0 ? '⌘[' : '⌘]'}). Hold to see more."
			disabled={!places.length}
			onpointerdown={press}
			onpointerup={release}
			onpointerleave={release}
			onclick={click}
			oncontextmenu={(e: MouseEvent) => {
				e.preventDefault();
				if (places.length) open = true;
			}}
			onkeydown={(e: KeyboardEvent) => {
				if (e.key === "ArrowDown" && places.length) {
					e.preventDefault();
					open = true;
				}
			}}
		>
			<Icon class="size-5" />
		</Button>
	{/snippet}
</Menu>
