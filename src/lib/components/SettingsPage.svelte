<!--
  SettingsPage: Settings, one tab at a time (Vault, Email, Email templates, Tax, Country groups, Invoice blocks,
  Export, Agents, Appearance). The tab
  editing something owns the top bar's Save and the leave guard; switching tabs asks it first.
  The shell remembers the tab, so another screen can open Settings on a given one.
-->
<script lang="ts">
	import type { OpenVault } from "$lib/api";
	import AgentsSettings from "./AgentsSettings.svelte";
	import AppearanceSettings from "./AppearanceSettings.svelte";
	import ExportSettings from "./ExportSettings.svelte";
	import BlockSettings from "./blocks/BlockSettings.svelte";
	import CountryGroups from "./blocks/CountryGroups.svelte";
	import EmailSettings from "./email/EmailSettings.svelte";
	import EmailTemplates from "./email/EmailTemplates.svelte";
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

	async function pick(id: SettingsTab) {
		if (id === tab) return;
		if (shell?.guard && !(await shell.guard())) return;
		if (shell) shell.settingsTab = id;
		else own = id;
	}

	/** Arrow keys move between tabs, as in any tab list. */
	function onkeydown(e: KeyboardEvent) {
		const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
		if (!step) return;
		e.preventDefault();
		const at = TABS.findIndex((t) => t.id === tab);
		const next = TABS[(at + step + TABS.length) % TABS.length];
		pick(next.id).then(() => document.getElementById(`settings-tab-${next.id}`)?.focus());
	}
</script>

<div class="flex flex-col gap-6">
	<div
		role="tablist"
		aria-label="Settings"
		tabindex="-1"
		class="flex w-fit flex-wrap gap-1 rounded-full bg-muted p-1"
		{onkeydown}
	>
		{#each TABS as t (t.id)}
			{@const selected = t.id === tab}
			<button
				type="button"
				role="tab"
				id="settings-tab-{t.id}"
				aria-selected={selected}
				aria-controls="settings-panel"
				tabindex={selected ? 0 : -1}
				class={[
					"h-8 rounded-full border px-3 text-sm whitespace-nowrap outline-none focus-visible:ring-3 focus-visible:ring-ring/50",
					selected
						? "surface-item glass-rim text-foreground"
						: "border-transparent text-muted-foreground hover:bg-hover hover:text-foreground",
				]}
				onclick={() => pick(t.id)}
			>
				{t.label}
			</button>
		{/each}
	</div>

	<div id="settings-panel" role="tabpanel" aria-labelledby="settings-tab-{tab}">
		{#if tab === "vault"}
			<VaultSettings {vault} {onswitch} />
		{:else if tab === "email"}
			<EmailSettings />
		{:else if tab === "templates"}
			<EmailTemplates />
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
		{:else}
			<BlockSettings />
		{/if}
	</div>
</div>
