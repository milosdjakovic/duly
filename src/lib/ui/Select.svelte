<!--
  Select: pick one value from a list. Vendor: shadcn-svelte select (Bits UI).
  <Select label="Currency" items={[{ value: "EUR", label: "Euro" }]} bind:value={currency} />
-->
<script lang="ts" module>
	export type SelectItem = { value: string; label: string; disabled?: boolean };
</script>

<script lang="ts">
	import { ChevronsUpDown } from "@lucide/svelte";
	import * as Vendor from "./vendor/select/index.js";
	import { EDGE_GAP } from "./floating";
	import Field, { describedBy } from "./Field.svelte";

	let {
		items,
		value = $bindable(""),
		placeholder = "Select",
		label,
		description,
		error,
		disabled = false,
		onchange,
		id: idProp,
		class: className = "",
		"aria-label": ariaLabel,
	}: {
		items: SelectItem[];
		value?: string;
		placeholder?: string;
		label?: string;
		/** Help under the field (an error replaces it). */
		description?: string;
		error?: string;
		disabled?: boolean;
		onchange?: (value: string) => void;
		id?: string;
		class?: string;
		/** For a select without a visible label, e.g. in a table row. */
		"aria-label"?: string;
	} = $props();

	const uid = $props.id();
	const id = $derived(idProp ?? uid);
	const selectedLabel = $derived(items.find((i) => i.value === value)?.label);
</script>

<Field {id} {label} {description} {error}>
	<Vendor.Root type="single" bind:value {disabled} {items} onValueChange={(v) => onchange?.(v)}>
		<!-- The library dims an empty value as "nothing picked"; an item may stand for "" (e.g.
		     "Automatic"), so only a value no item has looks like a placeholder. The vendor's
		     down-chevron gives way to the up/down pair macOS pop-up buttons use. -->
		<Vendor.Trigger
			{id}
			aria-label={ariaLabel}
			aria-describedby={describedBy(id, description, error)}
			class={[
				"h-auto min-h-9 data-[size=default]:h-auto w-full gap-2 py-1.5 whitespace-normal rounded-field border-transparent bg-control pr-2.25 pl-control shadow-none hover:bg-control-hover dark:bg-control dark:hover:bg-control-hover [&>svg:last-child]:hidden",
				selectedLabel !== undefined && "data-placeholder:text-foreground",
				className,
			]
				.filter(Boolean)
				.join(" ")}
		>
			<span class="min-w-0 flex-1 text-left whitespace-normal">{selectedLabel ?? placeholder}</span>
			<ChevronsUpDown class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
		</Vendor.Trigger>
		<Vendor.Content collisionPadding={EDGE_GAP} align="start">
			{#each items as item (item.value)}
				<Vendor.Item value={item.value} label={item.label} disabled={item.disabled} />
			{/each}
		</Vendor.Content>
	</Vendor.Root>
</Field>
