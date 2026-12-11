<!--
  TitleBar: the 52 px strip at the top of a window pane. It matches the macOS unified toolbar height,
  keeps the window draggable and holds a title and actions. Interactive children stay clickable:
  only the strip itself carries data-tauri-drag-region.
  `inset` leaves room for the traffic lights when the strip starts at the window's left edge.
-->
<script lang="ts">
	import type { Snippet } from "svelte";

	let {
		inset = false,
		overlay = false,
		children,
	}: { inset?: boolean; overlay?: boolean; children?: Snippet } = $props();
</script>

<div
	data-tauri-drag-region
	class={[
		"flex h-13 shrink-0 items-center gap-2 px-4 select-none",
		inset && "pl-24",
		overlay && "absolute inset-x-0 top-0 z-10",
	]}
>
	{@render children?.()}
</div>
