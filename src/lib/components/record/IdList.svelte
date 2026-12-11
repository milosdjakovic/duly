<!--
  IdList: registration, tax and VAT numbers as label + number rows, labels suggested for the
  country (any label can be typed). Used by the company and client forms.
  <IdList bind:ids={draft.ids} country={draft.country} />
-->
<script lang="ts">
	import { Plus, X } from "@lucide/svelte";
	import { Button, Combobox, Input } from "$lib/ui";
	import { idLabelSuggestions } from "$lib/data/id-labels";
	import type { Labeled } from "./fields";

	let { ids = $bindable(), country }: { ids: Labeled[]; country: string } = $props();

	const suggestions = $derived(idLabelSuggestions(country).map((l) => ({ value: l, label: l })));
</script>

{#each ids as id, i (id)}
	<div class="flex items-end gap-2">
		<Combobox
			class="flex-1"
			aria-label="ID label {i + 1}"
			items={suggestions}
			bind:value={id.label}
			allowCustom
			placeholder="Label"
			searchPlaceholder="Type a label"
		/>
		<div class="flex-1">
			<Input aria-label="ID number {i + 1}" bind:value={id.value} placeholder="Number" />
		</div>
		<Button icon variant="danger" aria-label="Remove ID {i + 1}" onclick={() => ids.splice(i, 1)}>
			<X />
		</Button>
	</div>
{/each}
<div>
	<Button
		variant="secondary"
		onclick={() => ids.push({ label: suggestions[ids.length]?.value ?? "", value: "" })}
	>
		<Plus /> Add ID
	</Button>
</div>
