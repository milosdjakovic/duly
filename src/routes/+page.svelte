<!-- Start: the open vault in the app shell, or the welcome screen. -->
<script lang="ts">
	import { listsFor, warmLists } from "$lib/components/lists";
	import { onMount } from "svelte";
	import { commands, errorText, onVaultChanged, onVaultReachable, type Status } from "$lib/api";
	import { Button, Loading } from "$lib/ui";
	import AppShell, { type Section } from "$lib/components/AppShell.svelte";
	import ProblemList from "$lib/components/ProblemList.svelte";
	import TitleBar from "$lib/components/TitleBar.svelte";
	import SettingsPage from "$lib/components/SettingsPage.svelte";
	import Clients from "$lib/components/clients/Clients.svelte";
	import Companies from "$lib/components/companies/Companies.svelte";
	import Services from "$lib/components/services/Services.svelte";
	import Invoices from "$lib/components/invoices/Invoices.svelte";
	import Quotes from "$lib/components/quotes/Quotes.svelte";
	import Schedules from "$lib/components/schedules/Schedules.svelte";
	import Overview from "$lib/components/overview/Overview.svelte";
	import Reports from "$lib/components/reports/Reports.svelte";
	import Welcome from "$lib/components/Welcome.svelte";

	let status = $state<Status | null>(null);
	let section = $state<Section>("overview");
	let switching = $state(false);
	// Before the screens draw: a list remembered from another vault must not show in this one.
	$effect.pre(() => listsFor(status?.vault?.path));
	let error = $state("");

	const titles: Record<Section, string> = {
		overview: "Overview",
		invoices: "Invoices",
		quotes: "Quotes",
		schedules: "Schedules",
		clients: "Clients",
		services: "Services",
		companies: "Companies",
		reports: "Reports",
		settings: "Settings",
	};

	async function load() {
		error = "";
		try {
			status = await commands.appStatus();
			section = "overview";
			switching = false;
			// Once Overview is up: the other lists, so a first visit to them draws at once.
			if (status.vault) setTimeout(warmLists, 1000);
		} catch (e) {
			error = errorText(e);
		}
	}

	onMount(load);

	// The watcher: the folder going away shows a bar; any change (a file, or a folder moved as a
	// whole) may fix or break a file, so the list of files that can't be read is looked at again.
	let reachable = $state(true);
	onMount(() => {
		const stopReach = onVaultReachable((r) => (reachable = r));
		const stopChanges = onVaultChanged(async (paths) => {
			if (!status?.vault || paths.length === 0) return;
			try {
				const problems = await commands.vaultProblems();
				if (status?.vault) status.vault.problems = problems;
			} catch {
				// Unreachable folder or similar: the bar or the next change says so.
			}
		});
		return () => {
			stopReach();
			stopChanges();
		};
	});
</script>

{#if error}
	<TitleBar overlay />
	<main class="flex h-full flex-col items-center justify-center gap-4 p-10">
		<p role="alert" class="text-sm text-destructive">{error}</p>
		<Button onclick={load}>Try again</Button>
	</main>
{:else if !status}
	<TitleBar overlay />
	<div class="relative h-full"><Loading /></div>
{:else if !status.vault || switching}
	<Welcome
		{status}
		onopened={load}
		onchange={(s) => (status = s)}
		onback={status.vault ? () => (switching = false) : undefined}
	/>
{:else}
	<!-- Another vault gets a new shell: its history holds places in the old one (NAV-13). -->
	{#key status.vault.path}
		<AppShell {section} title={titles[section]} onnavigate={(s) => (section = s)}>
			<div class="flex flex-col gap-content">
				{#if !reachable}
					<p
						role="alert"
						class="rounded-md border border-destructive/40 p-3 text-sm text-destructive"
					>
						The vault folder can't be reached. What you see stays here, but nothing can be saved
						until the folder is back.
					</p>
				{/if}
				{#if status.warning}
					<p role="status" class="rounded-md border border-border bg-muted p-3 text-sm">
						{status.warning}
					</p>
				{/if}
				{#if section === "settings"}
					<SettingsPage vault={status.vault} onswitch={() => (switching = true)} onopened={load} />
				{:else if section === "companies"}
					<Companies />
				{:else if section === "clients"}
					<Clients />
				{:else if section === "schedules"}
					<Schedules />
				{:else if section === "services"}
					<Services />
				{:else if section === "invoices"}
					<Invoices />
				{:else if section === "quotes"}
					<Quotes />
				{:else if section === "reports"}
					<Reports />
				{:else}
					<ProblemList problems={status.vault.problems} />
					<Overview />
				{/if}
			</div>
		</AppShell>
	{/key}
{/if}
