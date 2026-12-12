<!--
  Textarea: multi-line text with optional label, description and error. Grows with its content.
  Vendor: shadcn-svelte textarea + label.
  <Textarea label="Address" bind:value={address} description="One line per row, printed as typed." />
  `placeholders`: the field takes {{…}} placeholders; "Placeholder" at the label and "/" in the
  field offer them (F044).
  <Input label="Subject" bind:value={subject} placeholders={list} />
-->
<script lang="ts">
	import type { HTMLTextareaAttributes } from "svelte/elements";
	import { Textarea as VendorTextarea } from "./vendor/textarea/index.js";
	import Field, { describedBy } from "./Field.svelte";
	import PlaceholderButton from "./PlaceholderButton.svelte";
	import PlaceholderList from "./PlaceholderList.svelte";
	import { SlashPicker, insertText, type PlaceholderOption } from "./placeholders.svelte";

	let {
		value = $bindable(""),
		label,
		description,
		error,
		id: idProp,
		class: className = "",
		placeholders,
		...rest
	}: Omit<HTMLTextareaAttributes, "value" | "children"> & {
		value?: string;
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
	let el = $state<HTMLTextAreaElement | null>(null);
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
	<VendorTextarea
		bind:ref={el}
		{id}
		autocomplete="off"
		class="rounded-field border-field-border bg-field dark:bg-field shadow-none px-control py-2 {className}"
		bind:value
		aria-invalid={error ? true : undefined}
		aria-describedby={describedBy(id, description, error)}
		aria-controls={slash.open ? `${id}-placeholders` : undefined}
		aria-activedescendant={slash.open && slash.matches.length
			? `${id}-placeholders-${slash.active}`
			: undefined}
		{...rest}
		onblur={(e) => {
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
</Field>
