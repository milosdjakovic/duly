<!--
  PdfPages: an invoice's PDF as Rust rendered it, one image per page (decision 0024), scrolling
  inside its box. `pages` null: still being made.
-->
<script lang="ts">
	let {
		pages,
		error = "",
		class: className = "",
	}: { pages: string[] | null; error?: string; class?: string } = $props();
</script>

<div
	class="flex max-h-[62vh] flex-col items-center gap-4 overflow-y-auto rounded-md bg-muted p-4 {className}"
	role="group"
	aria-label="PDF"
>
	{#if error}
		<p role="alert" class="self-stretch text-sm text-destructive">{error}</p>
	{:else if !pages}
		<p class="appear-late py-16 text-sm text-muted-foreground">Making the PDF</p>
	{:else}
		{#each pages as src, i (i)}
			<img
				{src}
				alt="Page {i + 1} of {pages.length}"
				class="w-full max-w-[42rem] rounded-sm shadow-sm ring-1 ring-border"
			/>
		{/each}
	{/if}
</div>
