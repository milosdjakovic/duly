<!--
  ComputerSettings: what this computer does around the window (#3): the menu bar icon, opening at
  login, the daily notification of what's due. Each off until turned on, kept in this computer's
  app config, never in the vault. It only tells: nothing is sent by itself (decision 0031).
-->
<script lang="ts">
	import { commands } from "$lib/api";
	import { Switch } from "$lib/ui";

	let tray = $state(false);
	let atLogin = $state(false);
	let daily = $state(false);
	let error = $state<string | null>(null);

	$effect(() => {
		commands.backgroundSettings().then(
			(b) => {
				tray = b.tray ?? false;
				atLogin = b.at_login ?? false;
				daily = b.daily ?? false;
			},
			() => {},
		);
	});

	async function save(change: () => void, undo: () => void) {
		change();
		try {
			await commands.setBackground(tray, atLogin, daily);
			error = null;
		} catch {
			undo();
			error = "The setting couldn't be saved.";
		}
	}
</script>

<section aria-label="This computer" class="flex max-w-xl flex-col gap-6">
	<Switch
		label="Show Duly in the menu bar"
		description="Its menu says what's due. Closing the window keeps Duly running there."
		checked={tray}
		onchange={(on) =>
			save(
				() => (tray = on),
				() => (tray = !on),
			)}
	/>
	<Switch
		label="Open at login"
		description="With the menu bar icon on, Duly opens there, without a window."
		checked={atLogin}
		onchange={(on) =>
			save(
				() => (atLogin = on),
				() => (atLogin = !on),
			)}
	/>
	<Switch
		label="Notify me once a day about what's due"
		description="From 9:00, while Duly is running: invoices late or due this week, periods to bill, drafts to send. It only tells you; nothing is sent by itself."
		checked={daily}
		onchange={(on) =>
			save(
				() => (daily = on),
				() => (daily = !on),
			)}
	/>
	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
</section>
