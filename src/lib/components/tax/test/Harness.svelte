<!-- Test harness: the Tax settings inside the real shell, so top-bar Save and the leave guard work. -->
<script lang="ts">
	import AppShell, { type Section } from "../../AppShell.svelte";
	import TaxSettings from "../TaxSettings.svelte";

	let section = $state<Section>("settings");
</script>

<AppShell {section} title="Settings" onnavigate={(s) => (section = s)}>
	{#if section === "settings"}<TaxSettings />{:else}<p>Section {section}</p>{/if}
</AppShell>
