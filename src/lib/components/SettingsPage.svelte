<!--
  SettingsPage: Settings, one tab at a time (Vault, Languages, Email, Tax, Country groups, Invoice blocks,
  Export, Agents, Appearance, This computer). The tab
  editing something owns the top bar's Save and the leave guard; switching tabs asks it first.
  The shell remembers the tab, so another screen can open Settings on a given one.
-->
<script lang="ts">
	import type { OpenVault } from "$lib/api";
	import AgentsSettings from "./AgentsSettings.svelte";
	import AppearanceSettings from "./AppearanceSettings.svelte";
	import ComputerSettings from "./ComputerSettings.svelte";
	import ExportSettings from "./ExportSettings.svelte";
	import BlockSettings from "./blocks/BlockSettings.svelte";
	import CountryGroups from "./blocks/CountryGroups.svelte";
	import EmailTab from "./email/EmailTab.svelte";
	import LanguageSettings from "./languages/LanguageSettings.svelte";
	import { Tabs } from "$lib/ui";
	import { SETTINGS_TABS, useShell, type SettingsTab } from "./shell.svelte";
	import TaxSettings from "./tax/TaxSettings.svelte";
	import VaultSettings from "./VaultSettings.svelte";

	let {
		vault,
		onswitch,
		onopened = () => {},
	}: { vault: OpenVault; onswitch: () => void; onopened?: () => void } = $props();

	const shell = useShell();
	let own = $state<SettingsTab>("vault");
	const tab = $derived(shell ? shell.settingsTab : own);

	const TABS = SETTINGS_TABS;

	/** Switching tabs asks the tab editing something first. */
	async function pick(id: string) {
		if (shell?.guard && !(await shell.guard())) return false;
		if (shell) shell.settingsTab = id as SettingsTab;
		else own = id as SettingsTab;
	}
</script>

<div class="flex flex-col gap-content">
	<Tabs
		label="Settings"
		items={TABS}
		value={tab}
		onchange={pick}
		controls="settings-panel"
		id="settings-tab"
	/>

	<div id="settings-panel" role="tabpanel" aria-labelledby="settings-tab-{tab}">
		{#if tab === "vault"}
			<VaultSettings {vault} {onswitch} />
		{:else if tab === "languages"}
			<LanguageSettings />
		{:else if tab === "email"}
			<EmailTab />
		{:else if tab === "tax"}
			<TaxSettings />
		{:else if tab === "groups"}
			<CountryGroups />
		{:else if tab === "export"}
			<ExportSettings {onopened} />
		{:else if tab === "agents"}
			<AgentsSettings />
		{:else if tab === "appearance"}
			<AppearanceSettings />
		{:else if tab === "computer"}
			<ComputerSettings />
		{:else}
			<BlockSettings />
		{/if}
	</div>
</div>
