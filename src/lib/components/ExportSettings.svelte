<!--
  ExportSettings: what goes out of the vault, into a folder I pick (F017). Invoices as CSV and the
  sent invoices' PDFs for a range of issue dates; a backup of the whole vault as a zip, and a backup
  restored into an empty folder, which then opens as the vault.
-->
<script lang="ts">
	import { commands, errorText, pickBackup, pickFolder } from "$lib/api";
	import { Button, Input } from "$lib/ui";
	import { localToday } from "./invoices/format";

	let { onopened }: { onopened: () => void } = $props();

	let from = $state(`${localToday().slice(0, 4)}-01-01`);
	let to = $state(localToday());
	let busy = $state(false);
	let done = $state("");
	let error = $state("");

	async function run(job: () => Promise<string | null>) {
		busy = true;
		done = "";
		error = "";
		try {
			done = (await job()) ?? "";
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	const csv = () =>
		run(async () => {
			const folder = await pickFolder("Save the CSV in");
			if (!folder) return null;
			return `Saved ${await commands.exportInvoicesCsv(from, to, folder)}`;
		});

	const pdfs = () =>
		run(async () => {
			const folder = await pickFolder("Save the PDFs in");
			if (!folder) return null;
			const r = await commands.exportPdfs(from, to, folder);
			const saved = r.saved.length === 1 ? "1 PDF saved" : `${r.saved.length} PDFs saved`;
			const there = r.skipped.length
				? `; ${r.skipped.length} ${r.skipped.length === 1 ? "was" : "were"} there already and ${r.skipped.length === 1 ? "stays" : "stay"}.`
				: ".";
			return `${saved} in ${folder}${there}`;
		});

	const backup = () =>
		run(async () => {
			const folder = await pickFolder("Save the backup in");
			if (!folder) return null;
			return `Saved ${await commands.backupVault(folder)}`;
		});

	const restore = () =>
		run(async () => {
			const zip = await pickBackup("Choose a backup");
			if (!zip) return null;
			const folder = await pickFolder("Restore it into an empty folder");
			if (!folder) return null;
			const r = await commands.restoreBackup(zip, folder);
			if (r.result !== "ready") return null;
			onopened();
			return `Restored into ${folder}, now the open vault.`;
		});
</script>

<section aria-label="Export" class="flex max-w-2xl flex-col gap-6">

	<div class="flex flex-col gap-3">
		<h3 class="font-medium">Invoices</h3>
		<p class="text-sm text-muted-foreground">
			Invoices issued between these days, for your accountant. Drafts are left out; PDFs are of the sent ones.
		</p>
		<div class="flex flex-wrap items-end gap-3">
			<Input label="From" type="date" bind:value={from} />
			<Input label="To" type="date" bind:value={to} />
		</div>
		<div class="flex flex-wrap gap-2">
			<Button variant="secondary" disabled={busy || !from || !to} onclick={csv}>
				Invoices as CSV
			</Button>
			<Button variant="secondary" disabled={busy || !from || !to} onclick={pdfs}>
				PDFs of sent invoices
			</Button>
		</div>
	</div>

	<div class="flex flex-col gap-3">
		<h3 class="font-medium">Backup</h3>
		<p class="text-sm text-muted-foreground">
			The whole vault as one zip file. A backup restores into an empty folder, which then opens as
			the vault; the vault open now stays as it is.
		</p>
		<div class="flex flex-wrap gap-2">
			<Button variant="secondary" disabled={busy} onclick={backup}>Back up the vault</Button>
			<Button variant="secondary" disabled={busy} onclick={restore}>Restore a backup</Button>
		</div>
	</div>

	{#if done}
		<p role="status" class="text-sm break-words">{done}</p>
	{/if}
	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
</section>
