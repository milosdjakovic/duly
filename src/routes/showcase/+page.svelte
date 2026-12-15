<!--
  UI showcase (development only, `pnpm showcase`): every component of $lib/ui in its variants and
  states, sorted by atomic design (atomicdesign.bradfrost.com, chapter 2): atoms are the smallest
  parts, molecules a few atoms working as one, organisms the larger parts a screen is made of. The
  components are the real ones: a change here is a change everywhere. Light, dark, or both side by
  side (menus and popovers open in the page's theme). A new $lib/ui component gets an entry in its
  level (`src/lib/showcase-complete.test.ts` fails on a missing one).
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
		Chip,
		ClipMiddle,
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
		SidebarItem,
		Switch,
		Tabs,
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

	// State the demos share, so both columns of "side by side" move together.
	let name = $state("Example Ltd");
	let note = $state("Hello,\n\nPlease find attached invoice {{invoice.number}}.");
	let currency = $state("EUR");
	let country = $state("");
	let tags = $state(["retainer", "eu"]);
	let chips = $state(["EUR", "USD", "RSD"]);
	let shown = $state("overview");
	let tab = $state("income");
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
	const variants = ["primary", "secondary", "tertiary", "danger"] as const;

	/** The levels and their entries, in the order shown; the sidebar lists the same. */
	const levels = [
		{
			level: "Atoms",
			about: "The smallest parts: one control or mark, not broken down further.",
			entries: [
				"Button",
				"Keys",
				"Checkbox",
				"Switch",
				"Chip",
				"ClipMiddle",
				"SidebarItem",
				"MorphText",
				"HelpButton",
				"Loading",
			],
		},
		{
			level: "Molecules",
			about: "A few atoms working as one: a label, a control and its note; a button and its list.",
			entries: [
				"ButtonGroup",
				"Tabs",
				"Input",
				"Textarea",
				"TagInput",
				"Select",
				"Combobox",
				"Menu",
				"Disclosure",
			],
		},
		{
			level: "Organisms",
			about: "Larger parts a screen is made of, from molecules and atoms.",
			entries: ["CommandPalette", "Dialog", "RecordRows", "Form"],
		},
	];
	const id = (s: string) => s.toLowerCase();
</script>

<svelte:head><title>UI showcase</title></svelte:head>

<div class="flex h-full min-h-0 bg-sidebar text-foreground">
	<nav class="flex w-56 shrink-0 flex-col gap-4 overflow-y-auto p-4 text-sm" aria-label="Showcase">
		<h1 class="px-2 text-base font-semibold">UI showcase</h1>
		{#each levels as l (l.level)}
			<div class="flex flex-col gap-0.5">
				<a class="px-2 py-1 font-medium" href="#{id(l.level)}">{l.level}</a>
				{#each l.entries as e (e)}
					<a
						class="rounded-md px-2 py-1 text-muted-foreground hover:bg-hover hover:text-foreground"
						href="#{id(e)}"
					>
						{e}
					</a>
				{/each}
			</div>
		{/each}
		<div class="mt-auto px-2">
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
			<div class="surface-pane rounded-xl bg-background p-8">{@render gallery()}</div>
			{#if theme === "both"}
				<div class="dark surface-pane rounded-xl bg-background p-8 text-foreground">
					{@render gallery()}
				</div>
			{/if}
		</div>
	</main>
</div>

{#snippet entry(title: string, about: string, body: import("svelte").Snippet)}
	<section id={id(title)} class="flex scroll-mt-4 flex-col gap-4 border-b border-border pb-8">
		<div>
			<h3 class="font-semibold">{title}</h3>
			<p class="text-sm text-muted-foreground">{about}</p>
		</div>
		{@render body()}
	</section>
{/snippet}

{#snippet level(i: number, body: import("svelte").Snippet)}
	<div id={id(levels[i].level)} class="flex scroll-mt-4 flex-col gap-8">
		<div>
			<h2 class="text-xl font-semibold">{levels[i].level}</h2>
			<p class="text-sm text-muted-foreground">{levels[i].about}</p>
		</div>
		{@render body()}
	</div>
{/snippet}

{#snippet gallery()}
	<div class="flex flex-col gap-14">
		{@render level(0, atoms)}
		{@render level(1, molecules)}
		{@render level(2, organisms)}
	</div>
{/snippet}

<!-- Atoms -->

{#snippet atoms()}
	{@render entry("Button", "Four variants, text or icon (a circle), one height (36 px).", buttons)}
	{@render entry("Keys", "A shortcut as keycaps, one per key.", keys)}
	{@render entry("Checkbox", "One on/off choice inside a form.", checkboxes)}
	{@render entry("Switch", "A setting that acts at once, the switch at the row's end.", switches)}
	{@render entry("Chip", "A small value with a button to remove it.", chipList)}
	{@render entry(
		"ClipMiddle",
		"A long name cut in its middle, start and end kept, no ellipsis.",
		clipMiddle,
	)}
	{@render entry(
		"SidebarItem",
		"A section in the sidebar; in the rail only its icon, growing to its name on hover.",
		sidebarItems,
	)}
	{@render entry("MorphText", "A label that morphs when it changes (click it).", morphText)}
	{@render entry("HelpButton", "A round ? whose tooltip explains a screen.", help)}
	{@render entry("Loading", "A spinner, shown only after a moment.", loading)}
{/snippet}

{#snippet clipMiddle()}
	<div class="flex flex-col gap-2 text-sm">
		<ClipMiddle class="w-48" text="EX-36/2026 EXAMPLE TECHNOLOGIES LTD" />
		<ClipMiddle class="w-48" text="Invoices" />
	</div>
{/snippet}
{#snippet chipList()}
	<div class="flex flex-wrap items-center gap-1.5">
		{#each chips as c (c)}
			<Chip removeLabel="Remove {c}" onremove={() => (chips = chips.filter((x) => x !== c))}>
				{c}
			</Chip>
		{/each}
		{#if !chips.length}
			<Button variant="secondary" onclick={() => (chips = ["EUR", "USD", "RSD"])}>Put back</Button>
		{/if}
	</div>
{/snippet}
{#snippet sidebarItems()}
	<div class="flex gap-6">
		<div class="flex w-48 flex-col gap-1 rounded-md bg-sidebar p-2">
			<SidebarItem
				label="Overview"
				icon={FolderOpen}
				selected={shown === "overview"}
				onclick={() => (shown = "overview")}
			/>
			<SidebarItem
				label="Clients"
				icon={Users}
				selected={shown === "clients"}
				onclick={() => (shown = "clients")}
			/>
		</div>
		<div class="flex w-13 flex-col gap-1 rounded-md bg-sidebar p-2">
			<SidebarItem
				rail
				label="Overview"
				icon={FolderOpen}
				selected={shown === "overview"}
				onclick={() => (shown = "overview")}
			/>
			<SidebarItem
				rail
				label="Clients"
				icon={Users}
				selected={shown === "clients"}
				onclick={() => (shown = "clients")}
			/>
		</div>
	</div>
{/snippet}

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
{#snippet keys()}
	<div class="flex items-center gap-6">
		<Keys shortcut="⌘K" /><Keys shortcut="⌃⌘S" /><Keys shortcut="⌘[" />
	</div>
{/snippet}
{#snippet checkboxes()}
	<div class="flex flex-col gap-3">
		<Checkbox label="Send me a copy" bind:checked />
		<Checkbox label="Disabled" disabled />
	</div>
{/snippet}
{#snippet switches()}
	<div class="max-w-xl">
		<Switch
			label="Keep history"
			description="Every change is recorded on this computer."
			bind:checked={on}
		/>
	</div>
{/snippet}
{#snippet morphText()}
	<div>
		<Button onclick={() => (morph = (morph + 1) % morphs.length)}>
			<MorphText text={morphs[morph]} />
		</Button>
	</div>
{/snippet}
{#snippet help()}
	<div><HelpButton label="About this" text="A tooltip that explains a screen." /></div>
{/snippet}
{#snippet loading()}
	<div class="relative h-16 w-16 rounded-md border border-dashed border-border"><Loading /></div>
{/snippet}

<!-- Molecules -->

{#snippet molecules()}
	{@render entry(
		"ButtonGroup",
		"Buttons as one pill; each part highlights to the edge.",
		buttonGroups,
	)}
	{@render entry("Tabs", "One of a few views; arrow keys move between them.", tabsList)}
	{@render entry(
		"Input",
		"Label above, the field, a note or an error below; placeholders with / or the label's button.",
		inputs,
	)}
	{@render entry("Textarea", "Grows with its text; takes placeholders like Input.", textareas)}
	{@render entry("TagInput", "Values typed one by one: Enter or a comma adds one.", tagInputs)}
	{@render entry(
		"Select",
		"One value from a short list; opens at its left edge, at least as wide.",
		selects,
	)}
	{@render entry(
		"Combobox",
		"One value from a long list, by typing; custom values when allowed.",
		comboboxes,
	)}
	{@render entry("Menu", "A few actions behind one button.", menus)}
	{@render entry("Disclosure", "A part that opens when its summary is clicked.", disclosures)}
{/snippet}

{#snippet tabsList()}
	<Tabs
		label="Reports"
		items={[
			{ id: "income", label: "Income" },
			{ id: "unpaid", label: "Unpaid" },
			{ id: "tax", label: "Tax" },
		]}
		bind:value={tab}
	/>
{/snippet}
{#snippet buttonGroups()}
	<div class="flex items-center gap-3">
		<ButtonGroup label="History">
			<Button icon variant="tertiary" aria-label="Back"><ChevronLeft class="size-5" /></Button>
			<Button icon variant="tertiary" aria-label="Forward"><ChevronRight class="size-5" /></Button>
		</ButtonGroup>
		<ButtonGroup label="Three">
			<Button icon variant="tertiary" aria-label="Back"><ArrowLeft /></Button>
			<Button icon variant="tertiary" aria-label="Files"><FileText /></Button>
			<Button icon variant="tertiary" aria-label="People"><Users /></Button>
		</ButtonGroup>
	</div>
{/snippet}
{#snippet inputs()}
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
{/snippet}
{#snippet textareas()}
	<div class="max-w-2xl">
		<Textarea
			label="Message"
			bind:value={note}
			{placeholders}
			description="Type / for a placeholder."
		/>
	</div>
{/snippet}
{#snippet tagInputs()}
	<div class="max-w-2xl">
		<TagInput label="Tags" bind:values={tags} description="Enter or a comma adds one." />
	</div>
{/snippet}
{#snippet selects()}
	<div class="grid max-w-2xl gap-4 sm:grid-cols-2">
		<Select label="Currency" items={currencies} bind:value={currency} />
		<Select label="Narrow trigger" class="w-28" items={currencies} bind:value={currency} />
	</div>
{/snippet}
{#snippet comboboxes()}
	<div class="grid max-w-2xl gap-4 sm:grid-cols-2">
		<Combobox
			label="Country"
			items={countries}
			bind:value={country}
			placeholder="Choose a country"
		/>
		<Combobox label="Custom allowed" items={countries} allowCustom placeholder="Type anything" />
	</div>
{/snippet}
{#snippet menus()}
	<div class="flex items-center gap-4">
		<Menu label="More for Example Ltd" items={menuItems} />
		<span class="text-sm text-muted-foreground">
			Opens from the button's left edge, at least as wide.
		</span>
	</div>
{/snippet}
{#snippet disclosures()}
	<Disclosure summary="Advanced">
		<p class="text-sm text-muted-foreground">Things most people never need.</p>
	</Disclosure>
{/snippet}

<!-- Organisms -->

{#snippet organisms()}
	{@render entry(
		"CommandPalette",
		"The Search button grows into a field; the results move with it (⌘K in the app).",
		commands,
	)}
	{@render entry(
		"Dialog",
		"Cancel is added before the footer's actions; Esc does the same.",
		dialogs,
	)}
	{@render entry(
		"RecordRows",
		"A list that reads like a table: the row is still, its actions on the right.",
		rows,
	)}
	{@render entry("Form", "The pieces together, as a screen uses them.", form)}
{/snippet}

{#snippet commands()}
	<div class="flex h-72 items-start justify-center">
		<CommandPalette
			bind:open={palette}
			bind:query
			label="Go to or do"
			placeholder="Search (type > for commands)"
			shortcut="⌘K"
			groups={groups.map((g) => ({
				...g,
				items: g.items.filter((i) => i.label.toLowerCase().includes(query.toLowerCase())),
			}))}
			onselect={() => {}}
		/>
	</div>
{/snippet}
{#snippet dialogs()}
	<div><Button variant="secondary" onclick={() => (dialog = true)}>Open a dialog</Button></div>
	<Dialog bind:open={dialog} title="Delete draft?" description="This can't be undone.">
		{#snippet footer()}<Button variant="danger" onclick={() => (dialog = false)}>
				Delete
			</Button>{/snippet}
	</Dialog>
{/snippet}
{#snippet rows()}
	<RecordRows label="Invoices" columns="6.5rem minmax(8rem,1fr) 7.5rem">
		{#each ["EX-01/26", "EX-02/26"] as n (n)}
			<RecordRow
				name={n}
				main={{ label: "PDF", icon: FileText, onclick: () => {} }}
				more={menuItems}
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
{#snippet form()}
	<div class="flex max-w-2xl flex-col gap-4">
		<div class="flex items-center justify-between">
			<h4 class="font-semibold">New client</h4>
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
