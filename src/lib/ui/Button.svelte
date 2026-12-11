<!--
  Button: Duly's button. Vendor: shadcn-svelte button. Four variants:
  - primary (default): the selected sidebar tab (`tab` utility). The top bar's action is primary.
  - secondary: a filled pill (`bg-control`).
  - tertiary: no fill until hovered, like the sidebar toggle.
  - danger: removing or deleting something. Red text; hovered, a see-through red fill.
  <Button onclick={save}>Save</Button>
  <Button variant="secondary" href="/clients">Clients</Button>
  <Button icon variant="tertiary" aria-label="Collapse sidebar"><PanelLeft /></Button>
  <Button variant="danger" onclick={askDelete}>Delete client</Button>
  One size: every button is the control height (36 px), the height of inputs, selects and sidebar
  items. Text buttons are pills, `icon` buttons circles. Labels never end in "…". An icon button
  needs an aria-label.
-->
<script lang="ts">
	import type { Snippet } from "svelte";
	import type { HTMLButtonAttributes } from "svelte/elements";
	import {
		Button as VendorButton,
		type ButtonProps as VendorProps,
	} from "./vendor/button/index.js";

	type Variant = "primary" | "secondary" | "tertiary" | "danger";

	let {
		variant = "primary",
		href,
		icon = false,
		class: className,
		children,
		...rest
	}: Omit<HTMLButtonAttributes, "children"> & {
		variant?: Variant;
		href?: string;
		/** Icon only: a circle. */
		icon?: boolean;
		children?: Snippet;
	} = $props();

	// Every variant is built on the vendor's ghost (no fill of its own) and styled here.
	const filled =
		"border-transparent bg-control text-foreground shadow-none hover:bg-control-hover aria-expanded:bg-control-hover dark:border-transparent dark:bg-control dark:hover:bg-control-hover";
	const looks: Record<Variant, string> = {
		primary: "tab hover:bg-item-hover dark:hover:bg-item-hover",
		secondary: filled,
		tertiary:
			"text-muted-foreground hover:bg-hover hover:text-foreground aria-expanded:bg-hover dark:hover:bg-hover",
		danger:
			"border-transparent bg-control text-destructive shadow-none hover:bg-destructive/15 hover:text-destructive dark:bg-control dark:hover:bg-destructive/20",
	};
	// Text buttons: the control padding (12 px) and gap (8 px) of inputs and sidebar items; a
	// leading icon sits where a sidebar item's icon does (9 px plus the 1 px border).
	const padding = "px-control gap-2 has-[>svg:first-child]:pl-2.25";
</script>

<VendorButton
	variant="ghost"
	size={icon ? "icon" : "default"}
	class={[
		"rounded-full",
		looks[variant],
		// An icon that removes (×) stays unfilled until hovered, so rows of them stay quiet.
		icon && variant === "danger" && "bg-transparent text-muted-foreground dark:bg-transparent",
		!icon && padding,
		className,
	]}
	{href}
	{...rest as VendorProps}
>
	{@render children?.()}
</VendorButton>
