<!--
  PdfPages: an invoice's PDF as Rust rendered it, one image per page (decision 0024), scrolling
  inside its box. `pages` null: still being made. `fill`: no box, for the PDF shown on its own in
  the pane: the pages as wide as the pane (inside its padding) at `zoom` 1, wider or narrower as
  it zooms (bindable; a pinch on the trackpad zooms too, around the pointer, within ZOOM_MIN and
  ZOOM_MAX), with room around them for their edge and shadow. The page showing it says
  "Generating PDF" while they're made.
-->
<script module lang="ts">
	export const ZOOM_MIN = 0.5;
	export const ZOOM_MAX = 3;
	/** The zoom buttons' steps. */
	export const ZOOM_STEPS = [0.5, 0.67, 0.75, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3];
	export const clampZoom = (z: number) => Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, z));
	/** The next step in (1) or out (-1) from `z`. */
	export function stepZoom(z: number, way: 1 | -1): number {
		const next =
			way > 0
				? ZOOM_STEPS.find((s) => s > z + 0.001)
				: [...ZOOM_STEPS].reverse().find((s) => s < z - 0.001);
		return next ?? clampZoom(z);
	}
</script>

<script lang="ts">
	import { tick } from "svelte";

	let {
		pages,
		error = "",
		fill = false,
		zoom = $bindable(1),
		class: className = "",
	}: {
		pages: string[] | null;
		error?: string;
		fill?: boolean;
		zoom?: number;
		class?: string;
	} = $props();

	let box = $state<HTMLElement | null>(null);

	/** The nearest box that scrolls up and down (the main pane). */
	function scroller(el: HTMLElement): HTMLElement | null {
		for (let p = el.parentElement; p; p = p.parentElement) {
			const y = getComputedStyle(p).overflowY;
			if (y === "auto" || y === "scroll") return p;
		}
		return null;
	}

	/** Zooms to `to`, keeping the point under (x, y) where it is, as a pinch does. */
	async function zoomAt(to: number, x: number, y: number) {
		const next = clampZoom(to);
		if (!box || next === zoom) return;
		const inner = box.firstElementChild as HTMLElement;
		const r = inner.getBoundingClientRect();
		const fx = r.width ? (x - r.left) / r.width : 0;
		const fy = r.height ? (y - r.top) / r.height : 0;
		zoom = next;
		await tick();
		const after = inner.getBoundingClientRect();
		box.scrollLeft += after.left + fx * after.width - x;
		const up = scroller(box);
		if (up) up.scrollTop += after.top + fy * after.height - y;
	}

	// Pinch: WebKit's gesture events, or a wheel with ctrl (how other engines report it). Not
	// passive, so the window itself doesn't zoom.
	$effect(() => {
		const el = box;
		if (!el || !fill) return;
		let start = 1;
		const wheel = (e: WheelEvent) => {
			if (!e.ctrlKey) return;
			e.preventDefault();
			zoomAt(zoom * Math.exp(-e.deltaY / 100), e.clientX, e.clientY);
		};
		type Gesture = Event & { scale: number; clientX: number; clientY: number };
		const gesturestart = (e: Event) => {
			e.preventDefault();
			start = zoom;
		};
		const gesturechange = (e: Event) => {
			e.preventDefault();
			const g = e as Gesture;
			zoomAt(start * g.scale, g.clientX, g.clientY);
		};
		el.addEventListener("wheel", wheel, { passive: false });
		el.addEventListener("gesturestart", gesturestart);
		el.addEventListener("gesturechange", gesturechange);
		return () => {
			el.removeEventListener("wheel", wheel);
			el.removeEventListener("gesturestart", gesturestart);
			el.removeEventListener("gesturechange", gesturechange);
		};
	});
</script>

{#if fill}
	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
	<!-- Room for the pages' edge and shadow, which the scrolling box would cut off. At the sides
	     and the bottom it reaches into the pane's padding, so at 100% the pages are the pane's
	     width and end the pane's padding above its bottom. -->
	<div
		bind:this={box}
		class={["-mx-3 -mb-3 overflow-x-auto px-3 pt-3 pb-3", className]}
		role="group"
		aria-label="PDF"
	>
		<div class="mx-auto flex flex-col gap-6" style:width="{zoom * 100}%">
			{#each pages ?? [] as src, i (i)}
				<img
					{src}
					alt="Page {i + 1} of {pages?.length}"
					class="w-full rounded-sm shadow-md ring-1 ring-border"
				/>
			{/each}
		</div>
	</div>
{:else}
	<div
		class={[
			"flex max-h-[62vh] flex-col items-center gap-4 overflow-y-auto rounded-md bg-muted p-4",
			className,
		]}
		role="group"
		aria-label="PDF"
	>
		{#if error}
			<p role="alert" class="self-stretch text-sm text-destructive">{error}</p>
		{:else if !pages}
			<p class="appear-late py-16 text-sm text-muted-foreground">Making the PDF</p>
		{:else}
			{#each pages as src, i (i)}
				<img
					{src}
					alt="Page {i + 1} of {pages.length}"
					class="w-full max-w-[42rem] rounded-sm shadow-sm ring-1 ring-border"
				/>
			{/each}
		{/if}
	</div>
{/if}
