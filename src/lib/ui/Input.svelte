<!--
  Input: text-like input with optional label, description and error. Vendor: shadcn-svelte input + label.
  <Input label="Client name" bind:value={name} required />
  <Input label="Rate" type="number" bind:value={rate} error={rateError} />
  An empty date field shows its placeholder (e.g. what the date becomes if left empty), not the
  grey "today" WebKit draws, which reads like a value.
-->
<script lang="ts">
	import type { HTMLInputAttributes } from "svelte/elements";
	import { Input as VendorInput } from "./vendor/input/index.js";
	import Field, { describedBy } from "./Field.svelte";

	type TextType = "text" | "email" | "number" | "date" | "password" | "search" | "tel" | "url";

	let {
		value = $bindable(),
		type = "text",
		label,
		description,
		error,
		id: idProp,
		class: className = "",
		...rest
	}: Omit<HTMLInputAttributes, "type" | "value" | "files" | "children"> & {
		value?: string | number | null;
		type?: TextType;
		label?: string;
		/** Help under the field (an error replaces it). */
		description?: string;
		error?: string;
		id?: string;
		class?: string;
	} = $props();

	const uid = $props.id();
	const id = $derived(idProp ?? uid);
	let focused = $state(false);
	const blankDate = $derived(type === "date" && !value && !focused);
</script>

<Field {id} {label} {description} {error}>
	<div class="relative">
		<VendorInput
			{id}
			class="rounded-field border-field-border bg-field dark:bg-field shadow-none px-control {blankDate
				? '[&::-webkit-datetime-edit]:opacity-0'
				: ''} {className}"
			{type}
			bind:value
			aria-invalid={error ? true : undefined}
			aria-describedby={describedBy(id, description, error)}
			{...rest}
			onfocus={(e) => {
				focused = true;
				rest.onfocus?.(e);
			}}
			onblur={(e) => {
				focused = false;
				rest.onblur?.(e);
			}}
		/>
		{#if blankDate && rest.placeholder}
			<span
				aria-hidden="true"
				data-slot="date-placeholder"
				class="pointer-events-none absolute inset-y-0 left-0 flex items-center px-control text-sm text-muted-foreground"
			>
				{rest.placeholder}
			</span>
		{/if}
	</div>
</Field>
