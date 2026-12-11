<!--
  Field: the frame every input-like component shares: the label above, the control, then the
  error or the description below it. Used by Input, Textarea, Select, Combobox and TagInput, so they
  all read the same; screens use those, not Field.
  <Field {id} {label} {description} {error} class={className}>{@render control()}</Field>
  The control gets aria-describedby={describedBy(id, description, error)}. `action`: something at
  the label's end, like the placeholder button.
-->
<script lang="ts" module>
	/** The id of the message under a field, when there is one. */
	export function describedBy(id: string, description?: string, error?: string) {
		return error || description ? `${id}-msg` : undefined;
	}
</script>

<script lang="ts">
	import type { Snippet } from "svelte";
	import { Label as VendorLabel } from "./vendor/label/index.js";

	let {
		id,
		label,
		description,
		error,
		class: className = "",
		action,
		children,
	}: {
		id: string;
		label?: string;
		description?: string;
		error?: string;
		class?: string;
		action?: Snippet;
		children: Snippet;
	} = $props();
</script>

<div class="flex flex-col gap-1.5 {className}">
	{#if action}
		<div class="flex items-end justify-between gap-2">
			{#if label}<VendorLabel for={id}>{label}</VendorLabel>{:else}<span></span>{/if}
			{@render action()}
		</div>
	{:else if label}<VendorLabel for={id}>{label}</VendorLabel>{/if}
	{@render children()}
	{#if error}
		<p id="{id}-msg" class="text-sm text-destructive">{error}</p>
	{:else if description}
		<p id="{id}-msg" class="text-sm text-muted-foreground">{description}</p>
	{/if}
</div>
