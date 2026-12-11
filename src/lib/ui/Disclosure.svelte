<!--
  Disclosure: a section that opens when its summary is clicked, for things most people never
  need (an "Advanced" part of a settings tab). Closed by default; a chevron turns when open.
  <Disclosure summary="Advanced">(content)</Disclosure>
-->
<script lang="ts">
	import type { Snippet } from "svelte";
	import { ChevronRight } from "@lucide/svelte";

	let {
		summary,
		open = $bindable(false),
		children,
		class: className = "",
	}: { summary: string; open?: boolean; children: Snippet; class?: string } = $props();
</script>

<details bind:open class="group {className}">
	<summary
		class="flex w-fit cursor-default list-none items-center gap-1.5 rounded-full py-1 pr-2 font-medium outline-none select-none focus-visible:ring-3 focus-visible:ring-ring/50 [&::-webkit-details-marker]:hidden"
	>
		<ChevronRight
			class="size-4 text-muted-foreground transition-transform duration-200 ease-slide group-open:rotate-90"
			aria-hidden="true"
		/>
		{summary}
	</summary>
	<div class="flex flex-col gap-6 pt-4">
		{@render children()}
	</div>
</details>
