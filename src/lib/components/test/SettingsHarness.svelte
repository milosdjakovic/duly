<!-- Test harness: Settings inside the real shell, starting on a given tab. -->
<script lang="ts">
	import AppShell, { type Section } from "../AppShell.svelte";
	import SettingsPage from "../SettingsPage.svelte";

	let section = $state<Section>("settings");
	const vault = { name: "Invoices", path: "/vault", problems: [] };
</script>

<AppShell {section} title="Settings" onnavigate={(s) => (section = s)}>
	{#if section === "settings"}
		<SettingsPage {vault} onswitch={() => {}} />
	{:else}<p>Section {section}</p>{/if}
</AppShell>
