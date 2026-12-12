<!--
  TagInput: a list of short values typed one by one, e.g. email addresses or tags. Enter or a
  comma adds what was typed (pasting "a@x.com, b@x.com" adds both); leaving the field adds it too.
  Backspace in the empty field removes the last value; each value has its own remove button.
  `pending` is the text typed but not added yet, so a form can count it as an unsaved change.
  <TagInput label="To" bind:values={to} placeholder="name@example.com" />
  <TagInput label="Tags" bind:values={tags} description="For finding clients." />
-->
<script lang="ts">
	import { X } from "@lucide/svelte";
	import Field, { describedBy } from "./Field.svelte";

	let {
		values = $bindable([]),
		pending = $bindable(""),
		label,
		description,
		error,
		placeholder = "",
		type = "text",
		onchange,
		id: idProp,
		class: className = "",
		"aria-label": ariaLabel,
		autofocus = false,
	}: {
		values?: string[];
		/** Text typed but not added yet (added on Enter, a comma or leaving the field). */
		pending?: string;
		label?: string;
		/** Help under the field (an error replaces it). */
		description?: string;
		error?: string;
		placeholder?: string;
		type?: "text" | "email";
		onchange?: (values: string[]) => void;
		id?: string;
		class?: string;
		"aria-label"?: string;
		autofocus?: boolean;
	} = $props();

	const uid = $props.id();
	const id = $derived(idProp ?? uid);
	const name = $derived(ariaLabel ?? label ?? "value");

	function set(next: string[]) {
		values = next;
		onchange?.(next);
	}

	/** Adds every piece of `raw` split at commas, semicolons or line breaks (and spaces for emails). */
	function add(raw: string) {
		const split = type === "email" ? /[,;\s]+/ : /[,;\n]+/;
		const parts = raw
			.split(split)
			.map((p) => p.trim())
			.filter((p) => p && !values.includes(p));
		if (parts.length) set([...values, ...new Set(parts)]);
		pending = "";
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.key === "Enter" || e.key === ",") {
			if (!pending.trim()) return; // Enter in an empty field does what it would anyway
			e.preventDefault();
			add(pending);
		} else if (e.key === "Backspace" && pending === "" && values.length) {
			set(values.slice(0, -1));
		}
	}

	function onpaste(e: ClipboardEvent) {
		const pasted = e.clipboardData?.getData("text") ?? "";
		if (!/[,;\n]/.test(pasted)) return;
		e.preventDefault();
		add(pending + pasted);
	}
</script>

<Field {id} {label} {description} {error} class={className}>
	<div
		class="flex min-h-9 w-full flex-wrap items-center gap-1.5 rounded-field border border-field-border bg-field px-1.5 py-1 transition-[color,box-shadow] focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50"
	>
		{#each values as value, i (i)}
			<span
				class="flex items-center gap-1 rounded-full border border-border py-0.5 pr-1 pl-2.5 text-xs"
			>
				{value}
				<button
					type="button"
					class="rounded-full p-0.5 hover:bg-muted"
					aria-label="Remove {value} from {name}"
					onclick={() => set(values.filter((_, j) => j !== i))}
				>
					<X class="size-3" />
				</button>
			</span>
		{/each}
		<!-- svelte-ignore a11y_autofocus -->
		<input
			{id}
			autocomplete="off"
			type={type === "email" ? "email" : "text"}
			class="h-7 min-w-32 flex-1 bg-transparent px-1.5 text-base outline-none placeholder:text-muted-foreground md:text-sm"
			bind:value={pending}
			placeholder={values.length ? "" : placeholder}
			aria-label={label ? undefined : ariaLabel}
			aria-describedby={describedBy(id, description, error)}
			{autofocus}
			{onkeydown}
			{onpaste}
			onblur={() => pending.trim() && add(pending)}
		/>
	</div>
</Field>
