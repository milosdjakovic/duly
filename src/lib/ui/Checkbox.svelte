<!--
  Checkbox: one on/off choice with its label. Vendor: shadcn-svelte checkbox (Bits UI) + label.
  <Checkbox label="EUR" bind:checked={takesEur} />
-->
<script lang="ts">
	import { Checkbox as VendorCheckbox } from "./vendor/checkbox/index.js";
	import { Label as VendorLabel } from "./vendor/label/index.js";

	let {
		checked = $bindable(false),
		label,
		disabled = false,
		onchange,
		id: idProp,
		class: className = "",
	}: {
		checked?: boolean;
		label: string;
		disabled?: boolean;
		onchange?: (checked: boolean) => void;
		id?: string;
		class?: string;
	} = $props();

	const uid = $props.id();
	const id = $derived(idProp ?? uid);
</script>

<div class="flex items-center gap-2 {className}">
	<VendorCheckbox
		{id}
		class="border-transparent bg-control shadow-none dark:bg-control"
		bind:checked
		{disabled}
		onCheckedChange={(c) => onchange?.(c === true)}
	/>
	<VendorLabel for={id} class="font-normal">{label}</VendorLabel>
</div>
