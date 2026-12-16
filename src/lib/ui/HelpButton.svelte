<!--
  HelpButton: a round ? button that explains a screen. Hovering or focusing it shows the text in a
  tooltip below it, its right edge lined up with the button's. Vendor: shadcn-svelte tooltip
  (Bits UI). `label` names the button for screen readers; the text describes it. `side="top"`
  opens it above instead, for a button at the bottom of a pane. `bar` gives it the top bar's
  button look.
  <HelpButton label="About invoices" text="An invoice is what you send a client for work." />
-->
<script lang="ts">
	import { CircleQuestionMark } from "@lucide/svelte";
	import * as Vendor from "./vendor/tooltip/index.js";
	import Button from "./Button.svelte";
	import { EDGE_GAP } from "./floating";

	let {
		label,
		text,
		side = "bottom",
		open = $bindable(false),
		floating = false,
		bar = false,
		class: className = "",
	}: {
		/** The button's accessible name, e.g. "About invoices". */
		label: string;
		/** The explanation shown on hover or focus. */
		text: string;
		/** Where the text opens; its right edge always lines up with the button's. */
		side?: "bottom" | "top";
		open?: boolean;
		/** Over a pane's content (its corner): the glass button, lifted (`floating`). */
		floating?: boolean;
		/** In the top bar, beside its other buttons: their look (the tab), not lifted. */
		bar?: boolean;
		class?: string;
	} = $props();
</script>

<Vendor.Provider delayDuration={150}>
	<Vendor.Root bind:open>
		<Vendor.Trigger>
			{#snippet child({ props })}
				<Button
					{...props}
					icon
					variant={floating || bar ? "primary" : side === "top" ? "secondary" : "tertiary"}
					aria-label={label}
					class={[floating && "floating", className]}
				>
					<CircleQuestionMark />
				</Button>
			{/snippet}
		</Vendor.Trigger>
		<Vendor.Content
			{side}
			align="end"
			sideOffset={6}
			collisionPadding={EDGE_GAP}
			class="max-w-sm px-3 py-2 text-sm leading-snug"
		>
			{text}
		</Vendor.Content>
	</Vendor.Root>
</Vendor.Provider>
