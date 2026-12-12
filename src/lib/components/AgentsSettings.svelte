<!--
  AgentsSettings: what AI agents may do through the `duly` command and its MCP server (F033,
  decision 0021). Off by default; each vault is not allowed, read only, read and prepare drafts, or
  also edit files directly (F037). Connected Claude Code and Codex get a hook that asks before
  editing vault files (a switch each); the instructions agents get are shown as they are.
  Nothing an agent does is sent: drafts wait here. Installs the command, connects known agents by
  writing only the app's own entry in their settings, and lists what agents did lately.
-->
<script lang="ts">
	import { commands, errorText, type AgentsView } from "$lib/api";
	import { Button, Disclosure, Select, Switch, Textarea } from "$lib/ui";

	const ACCESS = [
		{ value: "none", label: "Not allowed" },
		{ value: "read", label: "Read only" },
		{ value: "drafts", label: "Read and prepare drafts" },
		{ value: "files", label: "Read, drafts and edit files" },
	];

	let view = $state<AgentsView | null>(null);
	let error = $state("");

	async function run(job: () => Promise<AgentsView>) {
		error = "";
		try {
			view = await job();
		} catch (e) {
			error = errorText(e);
		}
	}

	$effect(() => {
		run(() => commands.agentsSettings());
	});

	const other = $derived(view?.agents.find((a) => a.id === "cursor")?.snippet ?? "");

	function when(at: string): string {
		return at.slice(0, 16).replace("T", " ");
	}
</script>

<section aria-label="Agents" class="flex max-w-2xl flex-col gap-8">
	{#if view}
		<Switch
			label="MCP server"
			description="Lets AI agents like Claude Code, Codex and Cursor look things up and prepare drafts. They never send, number or lock an invoice."
			checked={view.enabled}
			onchange={(on) => run(() => commands.setAgentsEnabled(on))}
		/>

		<div class="flex flex-col gap-3">
			<h3 class="font-medium">Vaults</h3>
			{#if view.vaults.length === 0}
				<p class="text-sm text-muted-foreground">Open a vault first.</p>
			{/if}
			{#each view.vaults as v (v.path)}
				<Select
					label={v.name}
					description={v.path}
					items={ACCESS}
					value={v.access}
					disabled={!view.enabled}
					onchange={(access) => run(() => commands.setAgentVault(v.path, access))}
				/>
			{/each}
		</div>

		<div class="flex flex-col gap-3">
			<h3 class="font-medium">Agents</h3>
			<ul class="flex flex-col gap-2" aria-label="Agents">
				{#each view.agents as a (a.id)}
					<li class="flex flex-col gap-3 rounded-field bg-control px-4 py-3">
						<div class="flex items-center justify-between gap-3">
							<div class="flex min-w-0 flex-col">
								<span class="font-medium">{a.name}</span>
								<span class="text-xs text-muted-foreground" title={a.file}>
									{a.connected ? "Connected" : "Not connected"}
								</span>
							</div>
							<Button
								variant="secondary"
								aria-label="{a.connected ? 'Disconnect' : 'Connect'} {a.name}"
								onclick={() => run(() => commands.connectAgent(a.id, !a.connected))}
							>
								{a.connected ? "Disconnect" : "Connect"}
							</Button>
						</div>
						{#if a.connected && a.guard !== null}
							<Switch
								label="Ask before {a.name} edits vault files"
								description={a.id === "codex"
									? "Codex is stopped once and told to ask you in chat."
									: "Asked once per session."}
								checked={a.guard}
								onchange={(on) => run(() => commands.setAgentGuard(a.id, on))}
								class="text-sm"
							/>
						{/if}
					</li>
				{/each}
			</ul>
		</div>

		<div class="flex flex-col gap-3">
			<h3 class="font-medium">Recent agent activity</h3>
			{#if view.activity.length === 0}
				<p class="text-sm text-muted-foreground">Nothing yet.</p>
			{:else}
				<ul class="flex flex-col gap-1 text-sm" aria-label="Recent agent activity">
					{#each view.activity as a, i (i)}
						<li class="flex gap-3">
							<span class="shrink-0 text-muted-foreground tabular-nums">{when(a.at)}</span>
							<span class={a.ok ? "" : "text-destructive"}>
								{a.ok ? a.summary : `Refused: ${a.summary}`}
							</span>
						</li>
					{/each}
				</ul>
			{/if}
		</div>

		<Disclosure summary="Advanced">
			<div class="flex flex-col gap-3">
				<h3 class="font-medium">The duly command</h3>
				<p class="text-sm text-muted-foreground">
					{#if view.command.state === "installed"}
						Installed at <code>{view.command.path}</code>.
						{#if !view.command.on_path}
							Its folder isn't on your PATH yet: add it in your shell's settings.
						{/if}
					{:else if view.command.state === "standalone"}
						<!-- Installed on its own (F047): the app uses it and never installs over it. -->
						duly{view.command.version ? ` ${view.command.version}` : ""}, installed on its own at
						<code>{view.command.path}</code>. Agents and your terminal use it; update it the way you
						installed it.
					{:else if view.command.state === "other"}
						<code>{view.command.path}</code> runs another copy of the app. Install to point it at this
						one.
					{:else}
						Not installed. It goes in <code>{view.command.path}</code>.
					{/if}
				</p>
				<!-- A standalone duly needs no buttons: it's there, and the app leaves it alone. -->
				<div class={["flex gap-3", view.command.state === "standalone" && "hidden"]}>
					{#if view.command.state === "standalone"}
						<!-- nothing -->
					{:else if view.command.state === "installed"}
						<Button variant="secondary" onclick={() => run(() => commands.installCommand(false))}>
							Remove the command
						</Button>
					{:else}
						<Button variant="secondary" onclick={() => run(() => commands.installCommand(true))}>
							Install the command
						</Button>
					{/if}
				</div>
			</div>
			<Textarea
				label="For other agents"
				description="Add this MCP server in the agent's settings."
				value={other}
				rows={8}
				readonly
				class="font-mono text-xs"
			/>
			<Textarea
				label="What agents are told"
				description="Every connected agent gets this when it starts. Connecting also adds a hook for Claude Code and Codex that asks before they edit vault files directly."
				value={view.instructions}
				rows={14}
				readonly
				class="text-xs"
			/>
			<Textarea
				label="How agents import"
				description="What an agent reads before importing invoices from a spreadsheet or another app. Importing needs Read, drafts and edit files for the vault; each step is one entry in the vault's history."
				value={view.import_guide}
				rows={14}
				readonly
				class="text-xs"
			/>
		</Disclosure>
	{/if}

	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
</section>
