<!--
  Textarea: multi-line text with optional label, description and error. Grows with its content.
  Vendor: shadcn-svelte textarea + label.
  <Textarea label="Address" bind:value={address} description="One line per row, printed as typed." />
-->
<script lang="ts">
	import type { HTMLTextareaAttributes } from "svelte/elements";
	import { Textarea as VendorTextarea } from "./vendor/textarea/index.js";
	import Field, { describedBy } from "./Field.svelte";

	let {
		value = $bindable(""),
		label,
		description,
		error,
		id: idProp,
		class: className = "",
		...rest
	}: Omit<HTMLTextareaAttributes, "value" | "children"> & {
		value?: string;
		label?: string;
		/** Help under the field (an error replaces it). */
		description?: string;
		error?: string;
		id?: string;
		class?: string;
	} = $props();

	const uid = $props.id();
	const id = $derived(idProp ?? uid);
</script>

<Field {id} {label} {description} {error}>
	<VendorTextarea
		{id}
		class="rounded-field border-field-border bg-field dark:bg-field shadow-none px-control py-2 {className}"
		bind:value
		aria-invalid={error ? true : undefined}
		aria-describedby={describedBy(id, description, error)}
		{...rest}
	/>
</Field>
