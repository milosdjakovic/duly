<!--
  PdfPages: an invoice's PDF as Rust rendered it, one image per page (decision 0024), scrolling
  inside its box. `pages` null: still being made. `fill`: no box, the pages as wide as the space
  allows (up to a comfortable reading size), for the PDF shown on its own in the pane.
-->
<script lang="ts">
	let {
		pages,
		error = "",
		fill = false,
		class: className = "",
	}: { pages: string[] | null; error?: string; fill?: boolean; class?: string } = $props();
</script>

<div
	class={[
		"flex flex-col items-center gap-6",
		fill ? "pb-6" : "max-h-[62vh] gap-4 overflow-y-auto rounded-md bg-muted p-4",
		className,
	]}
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
				class={[
					"w-full rounded-sm ring-1 ring-border",
					fill ? "max-w-[56rem] shadow-md" : "max-w-[42rem] shadow-sm",
				]}
			/>
		{/each}
	{/if}
</div>
