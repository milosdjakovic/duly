<!--
  Switch: a setting that is on or off, with its label and an optional note, the switch at the row's
  end (like macOS settings). The knob is glass. Prefer it over Checkbox for settings that act at
  once; Checkbox is for choices inside a form.
  <Switch label="MCP server" description="Lets agents look things up." bind:checked={on} />
-->
<script lang="ts">
	import { Switch as VendorSwitch } from "./vendor/switch/index.js";
	import { Label as VendorLabel } from "./vendor/label/index.js";

	let {
		checked = $bindable(false),
		label,
		description,
		disabled = false,
		onchange,
		class: className = "",
	}: {
		checked?: boolean;
		label: string;
		description?: string;
		disabled?: boolean;
		onchange?: (checked: boolean) => void;
		class?: string;
	} = $props();

	const id = $props.id();
</script>

<div class="flex items-center justify-between gap-4 {className}">
	<div class="flex min-w-0 flex-col gap-0.5">
		<VendorLabel for={id} class="font-normal">{label}</VendorLabel>
		{#if description}
			<p id="{id}-note" class="text-sm text-muted-foreground">{description}</p>
		{/if}
	</div>
	<VendorSwitch
		{id}
		bind:checked
		{disabled}
		aria-describedby={description ? `${id}-note` : undefined}
		class="data-unchecked:bg-control dark:data-unchecked:bg-control"
		onCheckedChange={(c) => onchange?.(c)}
	/>
</div>
