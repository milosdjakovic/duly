// The only public entry point for UI components. Screens and app components import from "$lib/ui".
// Vendor code (shadcn-svelte / Bits UI) lives in ./vendor and must not be imported elsewhere.
export { default as Button } from "./Button.svelte";
export { default as Input } from "./Input.svelte";
export { default as Select, type SelectItem } from "./Select.svelte";
export { default as Dialog } from "./Dialog.svelte";
export { default as Textarea } from "./Textarea.svelte";
export { matchPlaceholders, type PlaceholderOption } from "./placeholders.svelte";
export { default as Checkbox } from "./Checkbox.svelte";
export { default as Combobox, type ComboboxItem } from "./Combobox.svelte";
export {
	default as CommandPalette,
	type PaletteGroup,
	type PaletteItem,
} from "./CommandPalette.svelte";
export { default as TagInput } from "./TagInput.svelte";
export { default as Menu, type MenuItem } from "./Menu.svelte";
export { default as HelpButton } from "./HelpButton.svelte";
export { default as ButtonGroup } from "./ButtonGroup.svelte";
export { default as Loading } from "./Loading.svelte";
export { default as MorphText } from "./MorphText.svelte";
export { default as Keys } from "./Keys.svelte";
export { default as Key } from "./Key.svelte";
export { default as Switch } from "./Switch.svelte";
export { default as Disclosure } from "./Disclosure.svelte";
export { default as Tabs, type TabItem } from "./Tabs.svelte";
export { default as Chip } from "./Chip.svelte";
export { default as ClipMiddle } from "./ClipMiddle.svelte";
export { default as SidebarItem } from "./SidebarItem.svelte";
