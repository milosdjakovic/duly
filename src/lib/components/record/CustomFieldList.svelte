<!--
  CustomFieldList: the user's own fields on a record (label, value, kind, where it prints). A
  saved field shows its placeholder, `{{<owner>.custom.<key>}}`. Used by the company and client
  forms; each passes the print places that make sense for it.
  <CustomFieldList bind:fields={draft.custom} owner="client" places={clientPlaces} />
-->
<script lang="ts">
	import { Plus } from "@lucide/svelte";
	import { Button, Input, Select, Textarea, type SelectItem } from "$lib/ui";
	import type { CustomField } from "./fields";

	let {
		fields = $bindable(),
		owner,
		places,
	}: { fields: CustomField[]; owner: "identity" | "client"; places: SelectItem[] } = $props();

	const kinds = [
		{ value: "", label: "Text" },
		{ value: "multiline", label: "Several lines" },
		{ value: "number", label: "Number" },
		{ value: "date", label: "Date" },
		{ value: "link", label: "Link" },
	];
</script>

{#each fields as field, i (field)}
	<div
		class="flex flex-col gap-3 rounded-xl border border-border p-4"
		role="group"
		aria-label="Field {i + 1}"
	>
		<div class="grid gap-3 sm:grid-cols-2">
			<Input label="Label" bind:value={field.label} />
			{#if field.type === "multiline"}
				<Textarea label="Value" bind:value={field.value} />
			{:else}
				<Input label="Value" bind:value={field.value} />
			{/if}
			<Select
				label="Kind"
				items={kinds}
				value={field.type ?? ""}
				onchange={(v) => (field.type = v || undefined)}
			/>
			<Select
				label="On the invoice"
				items={places}
				value={field.show_on_pdf ?? ""}
				onchange={(v) => (field.show_on_pdf = v || undefined)}
			/>
		</div>
		<div class="flex items-center gap-2">
			{#if field.key}
				<code class="flex-1 clip-end text-xs text-muted-foreground">
					{`{{${owner}.custom.${field.key}}}`}
				</code>
			{:else}
				<span class="flex-1 text-xs text-muted-foreground">
					Its placeholder appears after saving.
				</span>
			{/if}
			<Button variant="danger" onclick={() => fields.splice(i, 1)}>Remove field</Button>
		</div>
	</div>
{/each}
<div>
	<Button variant="secondary" onclick={() => fields.push({ label: "", value: "" })}>
		<Plus /> Add field
	</Button>
</div>
