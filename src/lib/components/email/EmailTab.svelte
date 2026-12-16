<!--
  EmailTab: Settings → Email. Two sections, Accounts (the accounts invoices are emailed from) and
  Templates (what those emails say). Editing an account or a template fills the tab; Back brings
  both sections again. The shell's `settingsAnchor` "templates" scrolls to the Templates section.
-->
<script lang="ts">
	import { tick } from "svelte";
	import EmailSettings from "./EmailSettings.svelte";
	import EmailTemplates from "./EmailTemplates.svelte";
	import { useShell } from "../shell.svelte";

	const shell = useShell();
	let accountOpen = $state(false);
	let templateOpen = $state(false);
	let templates = $state<HTMLElement | null>(null);

	$effect(() => {
		if (shell?.settingsAnchor !== "templates" || !templates) return;
		shell.settingsAnchor = null;
		const el = templates;
		tick().then(() => el.scrollIntoView({ block: "start" }));
	});
</script>

<div class="flex flex-col gap-content">
	{#if !templateOpen}
		<section aria-labelledby="email-accounts" class="flex flex-col gap-4">
			{#if !accountOpen}
				<h3 id="email-accounts" class="text-base font-semibold">Accounts</h3>
			{/if}
			<EmailSettings onediting={(on) => (accountOpen = on)} />
		</section>
	{/if}
	{#if !accountOpen}
		<section
			bind:this={templates}
			aria-labelledby="email-templates"
			class="flex scroll-mt-content flex-col gap-4"
		>
			{#if !templateOpen}
				<h3 id="email-templates" class="text-base font-semibold">Templates</h3>
			{/if}
			<EmailTemplates onediting={(on) => (templateOpen = on)} />
		</section>
	{/if}
</div>
