<!--
  Input: text-like input with optional label, description and error. Vendor: shadcn-svelte input + label.
  <Input label="Client name" bind:value={name} required />
  <Input label="Rate" type="number" bind:value={rate} error={rateError} />
  An empty date field shows its placeholder (e.g. what the date becomes if left empty), not the
  grey "today" WebKit draws, which reads like a value.
  `placeholders`: the field takes {{…}} placeholders; "Placeholder" at the label and "/" in the
  field offer them (F044).
  <Input label="Subject" bind:value={subject} placeholders={list} />
-->
<script lang="ts">
	import type { HTMLInputAttributes } from "svelte/elements";
	import { Input as VendorInput } from "./vendor/input/index.js";
	import Field, { describedBy } from "./Field.svelte";
	import PlaceholderButton from "./PlaceholderButton.svelte";
	import PlaceholderList from "./PlaceholderList.svelte";
	import { SlashPicker, insertText, type PlaceholderOption } from "./placeholders.svelte";

	type TextType = "text" | "email" | "number" | "date" | "password" | "search" | "tel" | "url";

	let {
		value = $bindable(),
		type = "text",
		label,
		description,
		error,
		id: idProp,
		class: className = "",
		placeholders,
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
		/** Placeholders the field offers, at its label and on "/". */
		placeholders?: PlaceholderOption[];
	} = $props();

	const uid = $props.id();
	const id = $derived(idProp ?? uid);
	let el = $state<HTMLInputElement | null>(null);
	const slash = new SlashPicker(
		() => placeholders ?? [],
		() => el,
	);
	/** Where the caret was when the field lost the focus: the label's button inserts there. */
	let caret: [number, number] | null = null;

	function pickAtCaret(key: string) {
		if (!el) return;
		const [start, end] = caret ?? [el.value.length, el.value.length];
		insertText(el, start, end, `{{${key}}}`);
	}
	let focused = $state(false);
	const blankDate = $derived(type === "date" && !value && !focused);
</script>

{#snippet pickButton()}
	<PlaceholderButton
		items={placeholders ?? []}
		field={label ?? rest["aria-label"] ?? undefined}
		disabled={!!rest.disabled || !!rest.readonly}
		onpick={pickAtCaret}
	/>
{/snippet}

<Field {id} {label} {description} {error} action={placeholders ? pickButton : undefined}>
	<div class="relative">
		<VendorInput
			bind:ref={el}
			{id}
			autocomplete="off"
			class="rounded-field border-field-border bg-field dark:bg-field shadow-none px-control {blankDate
				? '[&::-webkit-datetime-edit]:opacity-0'
				: ''} {className}"
			{type}
			bind:value
			aria-invalid={error ? true : undefined}
			aria-describedby={describedBy(id, description, error)}
			aria-controls={slash.open ? `${id}-placeholders` : undefined}
			aria-activedescendant={slash.open && slash.matches.length
				? `${id}-placeholders-${slash.active}`
				: undefined}
			{...rest}
			onfocus={(e) => {
				focused = true;
				rest.onfocus?.(e);
			}}
			onblur={(e) => {
				focused = false;
				caret = [e.currentTarget.selectionStart ?? 0, e.currentTarget.selectionEnd ?? 0];
				rest.onblur?.(e);
			}}
			onkeydown={(e) => {
				if (placeholders) slash.keydown(e);
				rest.onkeydown?.(e);
			}}
			oninput={(e) => {
				if (placeholders) slash.input();
				rest.oninput?.(e);
			}}
		/>
		{#if placeholders}<PlaceholderList picker={slash} anchor={el} id="{id}-placeholders" />{/if}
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
