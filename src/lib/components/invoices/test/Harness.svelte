<!-- Test harness: Invoices inside the real shell, so top-bar actions and the leave guard work. -->
<script lang="ts">
	import AppShell, { type Section } from "../../AppShell.svelte";
	import Invoices from "../Invoices.svelte";

	let section = $state<Section>("invoices");
</script>

<AppShell {section} title="Invoices" onnavigate={(s) => (section = s)}>
	{#if section === "invoices"}<Invoices />{:else}<p>Section {section}</p>{/if}
</AppShell>
