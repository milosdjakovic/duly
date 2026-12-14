<!--
  Chip: a small value in a pill with a button to remove it, as in TagInput and a bank account's
  currencies. `removeLabel` names the remove button for screen readers.
  <Chip removeLabel="Remove EUR" onremove={() => drop("EUR")}>EUR</Chip>
-->
<script lang="ts">
	import { X } from "@lucide/svelte";
	import type { Snippet } from "svelte";

	let {
		removeLabel,
		onremove,
		class: className = "",
		children,
	}: { removeLabel: string; onremove: () => void; class?: string; children: Snippet } = $props();
</script>

<span
	class={[
		"flex items-center gap-1 rounded-full border border-border py-0.5 pr-1 pl-2.5 text-xs",
		className,
	]}
>
	{@render children()}
	<button
		type="button"
		class="rounded-full p-0.5 hover:bg-muted"
		aria-label={removeLabel}
		onclick={onremove}
	>
		<X class="size-3" />
	</button>
</span>
