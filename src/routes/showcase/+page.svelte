<!--
  UI showcase (development only, `pnpm showcase`): every component of $lib/ui in its variants and
  states, and the combinations screens build from them, to look at and polish in one place. The
  components are the real ones: a change here is a change everywhere. Light, dark, or both side by
  side (menus and popovers open in the page's theme). Add a component here when it is added to
  $lib/ui.
-->
<script lang="ts">
	import {
		ArrowLeft,
		ChevronLeft,
		ChevronRight,
		FileText,
		FolderOpen,
		Pencil,
		Plus,
		Trash2,
		Users,
	} from "@lucide/svelte";
	import {
		Button,
		ButtonGroup,
		Checkbox,
		Combobox,
		CommandPalette,
		Dialog,
		Disclosure,
		HelpButton,
		Input,
		Keys,
		Loading,
		Menu,
		MorphText,
		Select,
		Switch,
		TagInput,
		Textarea,
	} from "$lib/ui";
	import RecordRow from "$lib/components/record/RecordRow.svelte";
	import RecordRows from "$lib/components/record/RecordRows.svelte";

	type Theme = "light" | "dark" | "both";
	// ?theme=dark or ?theme=both opens it that way, e.g. for a screenshot.
	const asked = new URLSearchParams(location.search).get("theme");
	let theme = $state<Theme>(asked === "dark" || asked === "both" ? asked : "light");
	$effect(() => {
		document.documentElement.classList.toggle("dark", theme === "dark");
	});

	// State the demos share, so both columns of "both" move together.
	let name = $state("Example Ltd");
	let note = $state("Hello,\n\nPlease find attached invoice {{invoice.number}}.");
	let currency = $state("EUR");
	let country = $state("");
	let tags = $state(["retainer", "eu"]);
	let checked = $state(true);
	let on = $state(true);
	let dialog = $state(false);
	let palette = $state(false);
	let query = $state("");
	let morph = $state(0);
	const morphs = ["Save", "Saving", "Saved"];

	const currencies = [
		{ value: "EUR", label: "Euro" },
		{ value: "USD", label: "US dollar" },
		{ value: "RSD", label: "Serbian dinar" },
	];
	const countries = [
		{ value: "DE", label: "Germany" },
		{ value: "GB", label: "United Kingdom" },
		{ value: "RS", label: "Serbia" },
		{ value: "US", label: "United States" },
	];
	const placeholders = [
		{ key: "invoice.number", example: "EX-01/26" },
		{ key: "client.name", example: "Example Ltd" },
		{ key: "invoice.due_date", example: "02/01/2027" },
	];
	const menuItems = [
		{ label: "Show in Finder", icon: FolderOpen, onselect: () => {} },
		{ label: "Delete", icon: Trash2, danger: true, onselect: () => {} },
	];
	const groups = [
		{
			heading: "Clients",
			items: [
				{ id: "c1", label: "Example Ltd", hint: "Clients", icon: Users },
				{ id: "c2", label: "Sample GmbH", hint: "Clients", icon: Users },
			],
		},
		{ heading: "Actions", items: [{ id: "a1", label: "New invoice", shortcut: "⌘N", icon: Plus }] },
	];

	const sections = [
		"Buttons",
		"Button group",
		"Fields",
		"Choices",
		"Menus",
		"Dialog",
		"Disclosure",
		"Command palette",
		"Small things",
		"Rows",
		"A form",
	];
	const id = (s: string) => s.toLowerCase().replace(/\s+/g, "-");
	const variants = ["primary", "secondary", "tertiary", "danger"] as const;
</script>

<svelte:head><title>UI showcase</title></svelte:head>

<div class="flex h-full min-h-0 bg-sidebar text-foreground">
	<nav class="flex w-52 shrink-0 flex-col gap-1 overflow-y-auto p-4 text-sm" aria-label="Sections">
		<p class="mb-2 px-2 font-semibold">UI showcase</p>
		{#each sections as s (s)}
			<a
				class="rounded-md px-2 py-1 text-muted-foreground hover:bg-hover hover:text-foreground"
				href="#{id(s)}"
			>
				{s}
			</a>
		{/each}
		<div class="mt-4 flex flex-col gap-2 px-2">
			<Select
				label="Theme"
				items={[
					{ value: "light", label: "Light" },
					{ value: "dark", label: "Dark" },
					{ value: "both", label: "Side by side" },
				]}
				bind:value={theme}
			/>
		</div>
	</nav>
	<main class="min-w-0 flex-1 overflow-y-auto p-2">
		<div class={["grid gap-2", theme === "both" && "grid-cols-2"]}>
			{#if theme === "both"}
				<div class="surface-pane rounded-xl bg-background p-8">{@render gallery()}</div>
				<div class="dark surface-pane rounded-xl bg-background p-8 text-foreground">
					{@render gallery()}
				</div>
			{:else}
				<div class="surface-pane rounded-xl bg-background p-8">{@render gallery()}</div>
			{/if}
		</div>
	</main>
</div>

{#snippet section(title: string, about: string, body: import("svelte").Snippet)}
	<section id={id(title)} class="flex scroll-mt-4 flex-col gap-4 border-b border-border pb-10">
		<div>
			<h2 class="text-lg font-semibold">{title}</h2>
			<p class="text-sm text-muted-foreground">{about}</p>
		</div>
		{@render body()}
	</section>
{/snippet}

{#snippet gallery()}
	<div class="flex flex-col gap-10">
		{#snippet buttons()}
			{#each variants as v (v)}
				<div class="flex flex-wrap items-center gap-3">
					<span class="w-20 text-xs text-muted-foreground">{v}</span>
					<Button variant={v}>Save</Button>
					<Button variant={v}><Plus />New client</Button>
					<Button variant={v} icon aria-label="Edit"><Pencil /></Button>
					<Button variant={v} disabled>Disabled</Button>
				</div>
			{/each}
		{/snippet}
		{@render section(
			"Buttons",
			"Button: four variants, text or icon (a circle), one height (36 px).",
			buttons,
		)}

		{#snippet group()}
			<div class="flex items-center gap-3">
				<ButtonGroup label="History">
					<Button icon variant="tertiary" aria-label="Back"><ChevronLeft class="size-5" /></Button>
					<Button icon variant="tertiary" aria-label="Forward">
						<ChevronRight class="size-5" />
					</Button>
				</ButtonGroup>
				<ButtonGroup label="Three">
					<Button icon variant="tertiary" aria-label="Back"><ArrowLeft /></Button>
					<Button icon variant="tertiary" aria-label="Files"><FileText /></Button>
					<Button icon variant="tertiary" aria-label="People"><Users /></Button>
				</ButtonGroup>
			</div>
		{/snippet}
		{@render section(
			"Button group",
			"ButtonGroup: buttons as one pill; each part highlights to the edge.",
			group,
		)}

		{#snippet fields()}
			<div class="grid max-w-2xl gap-4 sm:grid-cols-2">
				<Input label="Name" bind:value={name} />
				<Input
					label="With a note"
					description="Shown on the invoice."
					value=""
					placeholder="Optional"
				/>
				<Input label="With an error" value="12x" error="Use digits only." />
				<Input label="Disabled" value="Can't change" disabled />
				<Input label="Date" type="date" value="" />
				<Input label="Subject" value={"Invoice {{invoice.number}}"} {placeholders} />
			</div>
			<Textarea
				label="Message"
				bind:value={note}
				{placeholders}
				description="Type / for a placeholder."
			/>
			<TagInput label="Tags" bind:values={tags} description="Enter or a comma adds one." />
		{/snippet}
		{@render section(
			"Fields",
			"Input, Textarea, TagInput: label above, note or error below.",
			fields,
		)}

		{#snippet choices()}
			<div class="grid max-w-2xl gap-4 sm:grid-cols-2">
				<Select label="Currency" items={currencies} bind:value={currency} />
				<Combobox
					label="Country"
					items={countries}
					bind:value={country}
					placeholder="Choose a country"
				/>
				<Select label="Narrow trigger" class="w-28" items={currencies} bind:value={currency} />
				<Combobox
					label="Custom allowed"
					items={countries}
					allowCustom
					placeholder="Type anything"
				/>
			</div>
			<div class="flex max-w-2xl flex-col gap-3">
				<Checkbox label="Send me a copy" bind:checked />
				<Checkbox label="Disabled" disabled />
				<Switch
					label="Keep history"
					description="Every change is recorded on this computer."
					bind:checked={on}
				/>
			</div>
		{/snippet}
		{@render section(
			"Choices",
			"Select, Combobox, Checkbox, Switch. Lists open at the trigger's left edge, at least as wide.",
			choices,
		)}

		{#snippet menus()}
			<div class="flex items-center gap-6">
				<Menu label="More for Example Ltd" items={menuItems} />
				<span class="text-sm text-muted-foreground">
					⋮ menu: left-aligned, at least as wide as its trigger.
				</span>
			</div>
		{/snippet}
		{@render section("Menus", "Menu: a few actions behind one button.", menus)}

		{#snippet dialogs()}
			<div><Button variant="secondary" onclick={() => (dialog = true)}>Open a dialog</Button></div>
			<Dialog bind:open={dialog} title="Delete draft?" description="This can't be undone.">
				{#snippet footer()}<Button variant="danger" onclick={() => (dialog = false)}>
						Delete
					</Button>{/snippet}
			</Dialog>
		{/snippet}
		{@render section(
			"Dialog",
			"Dialog: Cancel is added before the footer's actions; Esc does the same.",
			dialogs,
		)}

		{#snippet disclosure()}
			<Disclosure summary="Advanced">
				<p class="text-sm text-muted-foreground">Things most people never need.</p>
			</Disclosure>
		{/snippet}
		{@render section(
			"Disclosure",
			"Disclosure: a part that opens when its summary is clicked.",
			disclosure,
		)}

		{#snippet commands()}
			<div class="flex h-80 justify-center">
				<CommandPalette
					bind:open={palette}
					bind:query
					label="Go to or do"
					placeholder="Search"
					shortcut="⌘K"
					groups={groups.map((g) => ({
						...g,
						items: g.items.filter((i) => i.label.toLowerCase().includes(query.toLowerCase())),
					}))}
					onselect={() => {}}
				/>
			</div>
		{/snippet}
		{@render section(
			"Command palette",
			"CommandPalette: the Search button grows into a field; the results move with it.",
			commands,
		)}

		{#snippet small()}
			<div class="flex flex-wrap items-center gap-6">
				<Keys shortcut="⌘K" />
				<Keys shortcut="⌃⌘S" />
				<Button onclick={() => (morph = (morph + 1) % morphs.length)}>
					<MorphText text={morphs[morph]} />
				</Button>
				<HelpButton label="About this" text="A tooltip that explains a screen." />
				<div class="relative h-16 w-16 rounded-md border border-dashed border-border">
					<Loading />
				</div>
			</div>
		{/snippet}
		{@render section(
			"Small things",
			"Keys, MorphText (click it), HelpButton, Loading (after a moment).",
			small,
		)}

		{#snippet rows()}
			<RecordRows label="Invoices" columns="6.5rem minmax(8rem,1fr) 7.5rem">
				{#each ["EX-01/26", "EX-02/26"] as n (n)}
					<RecordRow
						name={n}
						main={{ label: "PDF", icon: FileText, onclick: () => {} }}
						more={menuItems.map((m) => ({ ...m }))}
					>
						<span class="font-medium">{n}</span>
						<span>Example Ltd</span>
						<span class="text-right tabular-nums">250.00 EUR</span>
					</RecordRow>
				{/each}
			</RecordRows>
			<RecordRows label="Templates" columns="minmax(0,1fr)">
				<RecordRow name="Invoice email" main={{ label: "Edit", icon: Pencil, onclick: () => {} }}>
					<span class="flex min-w-0 flex-col gap-1">
						<span class="font-medium">Invoice email</span>
						<span class="text-muted-foreground">The app's. Invoice {"{{invoice.number}}"}</span>
					</span>
				</RecordRow>
			</RecordRows>
		{/snippet}
		{@render section(
			"Rows",
			"RecordRows and RecordRow: the row is still, its actions on the right.",
			rows,
		)}

		{#snippet form()}
			<div class="flex max-w-2xl flex-col gap-4">
				<div class="flex items-center justify-between">
					<h3 class="font-semibold">New client</h3>
					<div class="flex gap-2">
						<Button variant="secondary">Cancel</Button>
						<Button>Save</Button>
					</div>
				</div>
				<div class="grid gap-4 sm:grid-cols-2">
					<Input label="Name" bind:value={name} />
					<Combobox
						label="Country"
						items={countries}
						bind:value={country}
						placeholder="Choose a country"
					/>
					<Select label="Currency" items={currencies} bind:value={currency} />
					<Input label="Email" type="email" value="billing@example.com" />
				</div>
				<TagInput label="Tags" bind:values={tags} />
				<Switch label="Send reminders" bind:checked={on} />
			</div>
		{/snippet}
		{@render section("A form", "The pieces together, as a screen uses them.", form)}
	</div>
{/snippet}
