<!--
  AppShell: the window once a vault is open.
  - A top bar across the window (52 px, the macOS unified toolbar height): window controls, the
    sidebar button next to them, then the bar's own area. That area starts at the pane's left edge
    and never left of the sidebar button. Sections put their actions there.
  - The sidebar: full (names, resizable 150–320 px) or an icon rail. Items keep one layout in both,
    so collapsing only narrows the sidebar: icons stay put, names clip with an ellipsis.
    In the rail, a hovered icon grows to fit its name, over the pane. Motion: ui-layer.md. The title shows in the bar only
    in the rail, where the names are hidden.
  - The main pane: an inset panel (gap, border, centred shadow, glass rim; tokens.css). No dividers.
    No title inside it (the sidebar, or the bar in the rail, names the section) and the same
    padding on all four sides (src/AGENTS.md, Layout), always. A screen's help (`PaneHelp`) shows
    as a ? at the top bar's right end, after the section's actions.
  - Back and forward (NavButtons) start the bar's own area: they move through the places visited,
    sections, Settings tabs and the records screens report (shell.here), and a held button lists them.
  Keys: ⌃⌘S sidebar, ⌘1…⌘9 sections in order, ⌘, Settings, ⌘[ back, ⌘] forward (also the mouse's
  side buttons). Sidebar state and width are remembered; history lasts the session.
-->
<script lang="ts" module>
	export type Section =
		| "overview"
		| "invoices"
		| "quotes"
		| "schedules"
		| "clients"
		| "services"
		| "companies"
		| "reports"
		| "settings";
	export const MIN_WIDTH = 150;
	export const MAX_WIDTH = 320;
	export const STORE_KEY = "shell.sidebar";
</script>

<script lang="ts">
	import { onMount, tick, untrack, type Snippet } from "svelte";
	import { commands, onMenuPicked, onQuitRequested } from "$lib/api";
	import {
		ArrowLeft,
		ArrowRight,
		Building2,
		ChartColumn,
		FilePlus,
		FileSignature,
		FileText,
		Import,
		LayoutDashboard,
		Package,
		PanelLeft,
		Plus,
		Repeat,
		Settings,
		Users,
	} from "@lucide/svelte";
	import { Button, HelpButton, MorphText, SidebarItem } from "$lib/ui";
	import { fade } from "svelte/transition";
	import NavButtons from "./NavButtons.svelte";
	import { IMPORT, NEW } from "./history.svelte";
	import Palette, { type PaletteAction, type Target } from "./palette/Palette.svelte";
	import { provideShell, SETTINGS_TABS, type SettingsTab } from "./shell.svelte";

	type NavItem = { id: Section; label: string; icon: typeof Settings };

	let {
		section,
		title,
		onnavigate,
		children,
	}: {
		section: Section;
		title: string;
		onnavigate: (section: Section) => void;
		children: Snippet;
	} = $props();

	/** Sections in the list, in ⌘1… order. Each one's page is filled in by its feature. */
	const sections: NavItem[] = [
		{ id: "overview", label: "Overview", icon: LayoutDashboard },
		{ id: "invoices", label: "Invoices", icon: FileText },
		{ id: "quotes", label: "Quotes", icon: FileSignature },
		{ id: "schedules", label: "Schedules", icon: Repeat },
		{ id: "clients", label: "Clients", icon: Users },
		{ id: "services", label: "Services", icon: Package },
		{ id: "companies", label: "Companies", icon: Building2 },
		{ id: "reports", label: "Reports", icon: ChartColumn },
	];
	const settings: NavItem = { id: "settings", label: "Settings", icon: Settings };
	const icons = Object.fromEntries([...sections, settings].map((s) => [s.id, s.icon]));

	const isMac = typeof navigator !== "undefined" && navigator.userAgent.includes("Mac");
	// Spacing: one gap (--pane-gap, 8 px) between the window edge, the sidebar items, the pane and
	// the bar's controls. The macOS window controls end at about 76 px; the sidebar button keeps a
	// 12 px gap from them (the controls' own spacing is about 8 px, so it reads as a separate group).
	const GAP = 8;
	const BUTTON = 36;
	const buttonLeft = isMac ? 88 : GAP;
	const barMin = buttonLeft + BUTTON + 2 * GAP;
	const RAIL = 36 + 2 * GAP;

	function restore(): { rail: boolean; width: number } {
		try {
			const saved = JSON.parse(localStorage.getItem(STORE_KEY) ?? "{}");
			return { rail: saved.rail === true, width: clamp(Number(saved.width) || 240) };
		} catch {
			return { rail: false, width: 240 };
		}
	}
	function clamp(w: number) {
		return Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, Math.round(w)));
	}

	const shell = provideShell();
	shell.go = (target) => go(target);
	// Quit or window close with unsaved edits (Rust held it): ask like leaving a section does.
	onMount(() =>
		onQuitRequested(async () => {
			if (!shell.guard || (await shell.guard())) commands.quit().catch(() => {});
		}),
	);
	// The menu bar's File ▸ New and Import: the palette's action of the same id.
	onMount(() => onMenuPicked((action) => paletteActions.find((a) => a.id === action)?.run()));

	/** A click on a sidebar item. On the open section's, while a record is open: back to its
	 *  list (forms have no arrow of their own). Not `go`, which screens call to show a section
	 *  whose record they've just set (`openInvoice`). */
	async function pick(target: Section) {
		if (target !== section) return go(target);
		if (shell.history.here?.record) await openTarget({ section, record: null });
	}

	/** A rail item's width when grown: its own name, not the sidebar's width. */
	function fit(e: Event) {
		const item = e.currentTarget as HTMLElement;
		const label = item.querySelector("span");
		if (!label) return;
		// The text's own width, even while it's clipped (scrollWidth rounds down and cut names).
		const range = document.createRange();
		range.selectNodeContents(label);
		const text = Math.ceil(range.getBoundingClientRect?.().width ?? label.scrollWidth);
		// 9 px padding + 1 px border, 16 px icon, 10 px gap, the name, 12 px padding + 1 px border,
		// and 1 px so subpixel text never triggers the ellipsis.
		item.style.setProperty("--fit", `${50 + text}px`);
	}

	/** Switches section unless the current screen wants to keep the user (unsaved changes). */
	async function go(target: Section) {
		if (target === section) return true;
		if (shell.guard && !(await shell.guard())) return false;
		onnavigate(target);
		return true;
	}

	// Every section (and Settings tab) shown is a place in the history.
	$effect(() => {
		const tab = shell.settingsTab;
		const name = SETTINGS_TABS.find((t) => t.id === tab)?.label ?? "Settings";
		shell.enter(
			section === "settings"
				? { section, record: null, tab, label: name }
				: { section, record: null, label: title },
		);
	});

	/** Back (negative) or forward through the history, asking first about unsaved edits. */
	async function move(steps: number) {
		const to = shell.history.at + steps;
		if (!steps || to < 0 || to >= shell.history.places.length) return;
		// The guard hears where this goes: a screen may stay as it is for its own places.
		if (shell.guard && !(await shell.guard(shell.history.places[to]))) return;
		const place = shell.history.go(steps);
		if (!place) return;
		shell.moving = true;
		try {
			if (place.tab) shell.settingsTab = place.tab as SettingsTab;
			if (place.section !== section) {
				onnavigate(place.section as Section);
				await tick();
			}
			shell.reopen[place.section]?.(place.record);
			await tick();
		} finally {
			shell.moving = false;
		}
	}

	const saved = restore();
	let rail = $state(saved.rail);
	let width = $state(saved.width);
	let dragging = $state(false);

	const sideWidth = $derived(rail ? RAIL : width);
	const barLeft = $derived(Math.max(sideWidth, barMin));

	$effect(() => {
		localStorage.setItem(STORE_KEY, JSON.stringify({ rail, width }));
	});

	// Collapsing or expanding: one CSS transition (SLIDE) moves the sidebar's width, the pane's left
	// edge and the bar's back and forward together, on the same clock, so nothing drifts apart.
	// The pane's right edge never moves; its content widens as it goes.
	const SLIDE = "duration-240 ease-slide";
	/** True while the sidebar's width moves: the pane stays above it until it has landed. */
	let sliding = $state(false);
	function still() {
		return (
			typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches
		);
	}

	// The command palette (⌘K; ⌘O for records only).
	let palette = $state({ open: false, query: "", records: false, active: false });
	/** Open, the palette drops over the content: its field lands the content space below the
	 *  pane's top edge, still centred on the window, on a spring; the bar stays as it is (NAV-21).
	 *  Measured as it opens, from where the field rests in the bar: layout offsets, which a
	 *  palette still on its way back up (moved by a transform) doesn't change. */
	let mover = $state<HTMLElement | null>(null);
	let drop = $state(0);
	$effect.pre(() => {
		if (!palette.open) return;
		untrack(() => {
			const main = document.querySelector("main");
			const field = mover?.querySelector<HTMLElement>("[data-palette]");
			const bar = mover?.parentElement;
			if (!mover || !main || !field || !bar) return;
			const rest = bar.getBoundingClientRect().top + mover.offsetTop + field.offsetTop;
			const space = parseFloat(getComputedStyle(main).paddingTop) || 0;
			drop = main.getBoundingClientRect().top + space - rest;
		});
	});
	function showPalette(records: boolean) {
		if (palette.open && palette.records === records) {
			palette.open = false;
			return;
		}
		// Not over another dialog (a question about unsaved changes, a form in a dialog), nor an
		// open menu or list; a dialog on its way out doesn't count, nor the palette's own list
		// still fading out (⌘K pressed again while it closes opens it again).
		const over =
			"[role=dialog]:not([data-state=closed]), [role=alertdialog]:not([data-state=closed]), [role=menu], [role=listbox]";
		const blocking = [...document.querySelectorAll(over)].some((e) => !e.closest("[data-palette]"));
		if (!palette.open && blocking) return;
		palette = { ...palette, open: true, query: "", records };
	}
	/** Opens a section, a Settings tab or a record, asking first about unsaved edits. */
	async function openTarget(target: Target) {
		if (shell.guard && !(await shell.guard())) return;
		// Straight to a record: its section's list on the way isn't a place to come back to.
		shell.moving = target.record !== null;
		try {
			if (target.tab) shell.settingsTab = target.tab as SettingsTab;
			shell.settingsAnchor = target.anchor ?? null;
			if (target.section !== section) {
				onnavigate(target.section as Section);
				await tick();
			}
		} finally {
			shell.moving = false;
		}
		shell.reopen[target.section]?.(target.record);
	}
	const paletteActions: PaletteAction[] = $derived([
		{
			id: "new-invoice",
			label: "New invoice",
			shortcut: "⌘N",
			keywords: ["add"],
			icon: FilePlus,
			run: () => openTarget({ section: "invoices", record: NEW }),
		},
		{
			id: "new-quote",
			label: "New quote",
			keywords: ["add", "estimate", "offer"],
			icon: FileSignature,
			run: () => openTarget({ section: "quotes", record: NEW }),
		},
		{
			id: "import",
			label: "Import invoices",
			icon: Import,
			run: () => openTarget({ section: "invoices", record: IMPORT }),
		},
		{
			id: "new-client",
			label: "New client",
			keywords: ["add"],
			icon: Plus,
			run: () => openTarget({ section: "clients", record: NEW }),
		},
		{
			id: "new-service",
			label: "New service",
			keywords: ["add"],
			icon: Plus,
			run: () => openTarget({ section: "services", record: NEW }),
		},
		{
			id: "new-schedule",
			label: "New schedule",
			keywords: ["add"],
			icon: Plus,
			run: () => openTarget({ section: "schedules", record: NEW }),
		},
		{
			id: "new-company",
			label: "New company",
			keywords: ["add"],
			icon: Plus,
			run: () => openTarget({ section: "companies", record: NEW }),
		},
		{ id: "back", label: "Back", icon: ArrowLeft, shortcut: "⌘[", run: () => move(-1) },
		{ id: "forward", label: "Forward", icon: ArrowRight, shortcut: "⌘]", run: () => move(1) },
		{
			id: "sidebar",
			icon: PanelLeft,
			label: rail ? "Expand sidebar" : "Collapse sidebar",
			shortcut: "⌃⌘S",
			run: () => (rail = !rail),
		},
	]);
	const palettePlaces = [
		...sections.map((s, i) => ({ id: s.id, label: s.label, icon: s.icon, shortcut: `⌘${i + 1}` })),
		{ id: settings.id, label: settings.label, icon: settings.icon, shortcut: "⌘," },
	];

	function onkeydown(e: KeyboardEvent) {
		if (
			e.metaKey &&
			!e.ctrlKey &&
			!e.shiftKey &&
			(e.key.toLowerCase() === "k" || e.key.toLowerCase() === "o")
		) {
			e.preventDefault();
			showPalette(e.key.toLowerCase() === "o");
		} else if (e.metaKey && e.ctrlKey && e.key.toLowerCase() === "s") {
			e.preventDefault();
			rail = !rail;
		} else if (e.metaKey && !e.ctrlKey && (e.key === "[" || e.key === "]")) {
			e.preventDefault();
			move(e.key === "[" ? -1 : 1);
		} else if (e.metaKey && !e.ctrlKey && e.key === ",") {
			e.preventDefault();
			go("settings");
		} else if (e.metaKey && !e.ctrlKey && /^[1-9]$/.test(e.key)) {
			const target = sections[Number(e.key) - 1];
			if (target) {
				e.preventDefault();
				go(target.id);
			}
		}
	}

	function startResize(e: PointerEvent) {
		const handle = e.currentTarget as HTMLElement;
		handle.setPointerCapture(e.pointerId);
		const x0 = e.clientX;
		const w0 = width;
		dragging = true;
		const move = (ev: PointerEvent) => (width = clamp(w0 + ev.clientX - x0));
		const end = () => {
			dragging = false;
			handle.removeEventListener("pointermove", move);
			handle.removeEventListener("pointerup", end);
		};
		handle.addEventListener("pointermove", move);
		handle.addEventListener("pointerup", end);
	}

	function resizeKey(e: KeyboardEvent) {
		const step = e.shiftKey ? 40 : 16;
		if (e.key === "ArrowRight") width = clamp(width + step);
		else if (e.key === "ArrowLeft") width = clamp(width - step);
		else return;
		e.preventDefault();
	}
</script>

<!-- The mouse's side buttons (3 back, 4 forward), as in a browser. -->
<svelte:window
	{onkeydown}
	onmouseup={(e) => {
		if (e.button === 3 || e.button === 4) {
			e.preventDefault();
			move(e.button === 3 ? -1 : 1);
		}
	}}
/>

{#snippet item(target: NavItem)}
	<SidebarItem
		label={target.label}
		icon={target.icon}
		selected={section === target.id}
		{rail}
		onclick={() => pick(target.id)}
		onpointerenter={fit}
		onfocus={fit}
	/>
{/snippet}

<div class="relative flex h-full flex-col bg-sidebar bg-(image:--sidebar-gradient)">
	<!-- Top bar. Only the strip itself is a drag region; its buttons stay clickable. -->
	<div data-tauri-drag-region class="relative h-13 shrink-0 select-none">
		<div class="absolute top-1/2 -translate-y-1/2" style:left="{buttonLeft}px">
			<Button
				icon
				variant="tertiary"
				aria-label={rail ? "Expand sidebar" : "Collapse sidebar"}
				aria-pressed={rail}
				title="{rail ? 'Expand' : 'Collapse'} sidebar (⌃⌘S)"
				onclick={() => (rail = !rail)}
			>
				<PanelLeft />
			</Button>
		</div>
		<!-- Starts at the pane's left edge and moves with it. -->
		<div
			data-tauri-drag-region
			class={[
				"absolute inset-y-0 flex items-center gap-2",
				dragging ? `transition-opacity ${SLIDE}` : `transition-[left,opacity] ${SLIDE}`,
			]}
			style:left="{barLeft}px"
		>
			<NavButtons history={shell.history} {icons} onmove={move} />
			<!-- Shown in the rail, where the names are hidden; fades rather than jumps. Screen readers
			     always have it. -->
			<h1
				class={[
					"ml-1 text-sm font-semibold whitespace-nowrap transition-opacity duration-240 ease-slide",
					!rail && "pointer-events-none opacity-0",
				]}
			>
				{title}
			</h1>
		</div>
		<!-- The command palette, centred on the window: a Search button that grows into the field,
		     its results below. Open, it drops over the content on a spring and the bar stays as it
		     is (NAV-21). Narrow windows show it only while open (⌘K). Centred by layout across the
		     whole bar (clicks pass through to the bar beside it), so only the drop animates: a
		     sideways -50% shift would follow the width late and swing it off centre. -->
		<div
			bind:this={mover}
			style:--drop="{drop}px"
			class={[
				"pointer-events-none absolute inset-0 z-30 items-center justify-center",
				"transition-transform duration-380 ease-spring *:pointer-events-auto",
				palette.open && "translate-y-(--drop)",
				palette.active ? "flex" : "hidden lg:flex",
			]}
		>
			<Palette
				bind:open={palette.open}
				bind:query={palette.query}
				bind:active={palette.active}
				records={palette.records}
				places={palettePlaces}
				actions={paletteActions}
				{icons}
				onopen={openTarget}
			/>
		</div>
		<!-- The section's actions. Extras fade in place (old and new share one grid cell, right-aligned);
		     the main button stays and only its label morphs (New client into Save). -->
		<div data-tauri-drag-region class="absolute inset-y-0 right-pane flex items-center gap-2">
			<div class="grid grid-cols-[100%] items-center justify-items-end">
				{#key shell.actions}
					<div
						class="col-start-1 row-start-1 flex items-center gap-2"
						in:fade={{ duration: still() ? 0 : 150, delay: still() ? 0 : 60 }}
						out:fade={{ duration: still() ? 0 : 100 }}
					>
						{@render shell.actions?.()}
					</div>
				{/key}
			</div>
			{#if shell.primary}
				{@const primary = shell.primary}
				<div transition:fade={{ duration: still() ? 0 : 150 }}>
					<Button
						variant={primary.variant ?? "primary"}
						disabled={primary.disabled}
						title={primary.title}
						onclick={() => shell.primary?.onclick()}
					>
						<MorphText text={primary.label} />
					</Button>
				</div>
			{/if}
			<!-- The screen's help last, at the bar's right end, so it never covers the pane's content. -->
			{#if shell.help}
				<div transition:fade={{ duration: still() ? 0 : 150 }}>
					<HelpButton label={shell.help.about} text={shell.help.text} bar />
				</div>
			{/if}
		</div>
	</div>

	<div class="relative flex min-h-0 flex-1">
		<aside
			class={[
				// Not clipped: rail items grow over the pane on hover (items clip their own text).
				// Out of the flow, so its width animates without laying out the pane. No background of
				// its own (the window's shows through): the pane slides over it like a drawer, and it
				// comes on top only in the rail, at rest, for icons that grow over the pane.
				"absolute inset-y-0 left-0 flex flex-col text-sidebar-foreground",
				rail && !sliding ? "z-20" : "z-0",
				!dragging && `transition-[width] ${SLIDE}`,
			]}
			style:width="{sideWidth}px"
			ontransitionrun={(e) => e.target === e.currentTarget && (sliding = true)}
			ontransitionend={(e) => e.target === e.currentTarget && (sliding = false)}
			ontransitioncancel={(e) => e.target === e.currentTarget && (sliding = false)}
		>
			<nav aria-label="Sections" class="flex flex-1 flex-col gap-1 px-pane">
				{#each sections as s (s.id)}{@render item(s)}{/each}
			</nav>
			<div class="px-pane pb-pane">
				{@render item(settings)}
			</div>
		</aside>

		<div
			class={[
				"relative z-10 mr-pane mb-pane flex min-w-0 flex-1 contain-layout",
				!dragging && `transition-[margin-left] ${SLIDE}`,
			]}
			style:margin-left="{sideWidth}px"
		>
			{#if !rail}
				<div
					role="separator"
					aria-orientation="vertical"
					aria-label="Sidebar width"
					aria-valuenow={width}
					aria-valuemin={MIN_WIDTH}
					aria-valuemax={MAX_WIDTH}
					tabindex="0"
					class="absolute inset-y-0 -left-1.5 z-10 w-3 cursor-col-resize focus-visible:outline-none"
					onpointerdown={startResize}
					onkeydown={resizeKey}
				></div>
			{/if}
			<!-- The rim and shadow sit on a frame that doesn't scroll; the content scrolls inside it. -->
			<div
				class="surface-pane glass-rim relative flex min-w-0 flex-1 overflow-hidden rounded-pane border"
			>
				<!-- The same padding on all four sides. -->
				<main class="min-w-0 flex-1 overflow-y-auto p-content">
					{@render children()}
				</main>
			</div>
		</div>
	</div>
</div>
