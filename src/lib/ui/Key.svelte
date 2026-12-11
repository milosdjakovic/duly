<!--
  Key: one keycap, e.g. ⌘ or K. Keys puts a shortcut's caps together; use Key alone for a single
  key in text ("press <Key>Esc</Key>").
  <Key>⌘</Key>
-->
<script lang="ts">
	import type { Snippet } from "svelte";
	import type { HTMLAttributes } from "svelte/elements";
	import { cn } from "$lib/utils.js";

	let {
		children,
		class: className,
		...rest
	}: HTMLAttributes<HTMLElement> & { children: Snippet; class?: string } = $props();
</script>

<kbd
	{...rest}
	class={cn(
		"grid h-5 min-w-5 place-items-center rounded-sm border border-border bg-muted px-1 font-sans text-[11px] leading-none font-medium text-muted-foreground",
		className,
	)}
>
	{@render children()}
</kbd>
