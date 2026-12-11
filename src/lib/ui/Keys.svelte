<!--
  Keys: a keyboard shortcut as keycaps (Key), one per key ("⌃⌘S" → ⌃ ⌘ S), so it reads as keys to press.
  Read out whole by screen readers. Muted; the caller places it (e.g. `ml-auto` at a row's end).
  <Keys shortcut="⌘K" />
-->
<script lang="ts">
	import { cn } from "$lib/utils.js";
	import Key from "./Key.svelte";

	let { shortcut, class: className }: { shortcut: string; class?: string } = $props();

	/** Modifier symbols are keys of their own; whatever follows them is the last key. */
	const keys = $derived.by(() => {
		const out: string[] = [];
		let rest = shortcut;
		while (rest && "⌃⌥⇧⌘".includes(rest[0])) {
			out.push(rest[0]);
			rest = rest.slice(1);
		}
		if (rest) out.push(rest);
		return out;
	});
</script>

<kbd
	aria-label={shortcut}
	class={cn("inline-flex shrink-0 items-center gap-0.5 font-sans", className)}
>
	{#each keys as key, i (i)}
		<Key aria-hidden="true">{key}</Key>
	{/each}
</kbd>
