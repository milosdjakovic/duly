<!-- A field with placeholders inside an open dialog, for the picker's Esc test. -->
<script lang="ts">
	import Dialog from "../Dialog.svelte";
	import Input from "../Input.svelte";
	import type { PlaceholderOption } from "../placeholders.svelte";

	let { items, onclose }: { items: PlaceholderOption[]; onclose: () => void } = $props();
	let open = $state(true);
	let value = $state("");
</script>

<Dialog bind:open title="Send email" {onclose}>
	<Input label="Subject" bind:value placeholders={items} />
</Dialog>
