<!--
  Dialog: modal with title, optional description, body and footer. Vendor: shadcn-svelte dialog (Bits UI).
  No × in the corner: the last button at the bottom always leaves the dialog. The Dialog adds it
  itself, "Cancel" before the footer's actions, or "Close" when there are none (an explanation),
  so the footer holds only the actions. Esc does the same.
  <Dialog bind:open title="Delete draft?" description="This can't be undone.">
    {#snippet footer()}<Button variant="danger" onclick={remove}>Delete</Button>{/snippet}
  </Dialog>
  <Dialog open={inUse !== null} title="Still in use" onclose={() => (inUse = null)}>…</Dialog>
-->
<script lang="ts">
	import type { Snippet } from "svelte";
	import * as Vendor from "./vendor/dialog/index.js";
	import Button from "./Button.svelte";

	let {
		open = $bindable(false),
		title,
		description,
		dismiss,
		onclose,
		children,
		footer,
		class: className = "",
	}: {
		open?: boolean;
		title: string;
		description?: string;
		/** The leaving button's label; default "Cancel" with a footer, "Close" without. */
		dismiss?: string;
		/** Called whenever the dialog closes without one of the footer's actions doing it. */
		onclose?: () => void;
		children?: Snippet;
		footer?: Snippet;
		class?: string;
	} = $props();

	function leave() {
		open = false;
		onclose?.();
	}
</script>

<Vendor.Root bind:open onOpenChange={(o) => !o && onclose?.()}>
	<!-- Never taller than the window: the title and the buttons stay, the middle scrolls. -->
	<Vendor.Content
		class={[
			"max-h-[calc(100dvh-2rem)]",
			children && "grid-rows-[auto_minmax(0,1fr)_auto]",
			className,
		]}
		showCloseButton={false}
	>
		<Vendor.Header>
			<Vendor.Title>{title}</Vendor.Title>
			{#if description}<Vendor.Description>{description}</Vendor.Description>{/if}
		</Vendor.Header>
		{#if children}
			<!-- Padding so focus rings aren't cut where it scrolls. -->
			<div class="-mx-1 grid min-h-0 gap-6 overflow-y-auto px-1 py-1">{@render children()}</div>
		{/if}
		<Vendor.Footer>
			<Button variant="secondary" onclick={leave}>
				{dismiss ?? (footer ? "Cancel" : "Close")}
			</Button>
			{@render footer?.()}
		</Vendor.Footer>
	</Vendor.Content>
</Vendor.Root>
