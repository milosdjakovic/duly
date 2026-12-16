<!--
  Loading: a spinner centred in the nearest positioned box (the main pane, by default), for a
  screen or form that is still reading the vault. It shows only if loading takes a while
  (`appear-late`), so a quick load doesn't flash it. No text: screen readers hear "Loading".
  `label`: what is being made, said under the spinner and to screen readers ("Generating PDF").
  `now`: shows at once (fading in), for work that takes a while every time, like making a PDF.
  {#if loading}<Loading />{:else}...{/if}
-->
<script lang="ts">
	import { LoaderCircle } from "@lucide/svelte";

	let { label = "", now = false }: { label?: string; now?: boolean } = $props();
</script>

<div
	role="status"
	aria-label={label || "Loading"}
	class={[
		now ? "fade-in" : "appear-late",
		"pointer-events-none absolute inset-0 grid place-items-center",
	]}
>
	<div class="flex flex-col items-center gap-3">
		<LoaderCircle class="size-6 animate-spin text-muted-foreground" aria-hidden="true" />
		{#if label}<p class="text-sm text-muted-foreground">{label}</p>{/if}
	</div>
</div>
