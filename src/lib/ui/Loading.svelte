<!--
  Loading: a spinner centred in the nearest positioned box (the main pane, by default), for a
  screen or form that is still reading the vault. It shows only if loading takes a while
  (`appear-late`), so a quick load doesn't flash it. No text: screen readers hear "Loading".
  {#if loading}<Loading />{:else}...{/if}
-->
<script lang="ts">
	import { LoaderCircle } from "@lucide/svelte";
</script>

<div
	role="status"
	aria-label="Loading"
	class="appear-late pointer-events-none absolute inset-0 grid place-items-center"
>
	<LoaderCircle class="size-6 animate-spin text-muted-foreground" aria-hidden="true" />
</div>
