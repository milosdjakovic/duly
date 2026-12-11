// System light/dark appearance, read from the native window (not the web view's
// prefers-color-scheme, which doesn't follow the system reliably inside the Tauri web view).
// The window is set to light or dark when the user chose one (Settings → Appearance, F029).
import { getCurrentWindow } from "@tauri-apps/api/window";

function apply(theme: "light" | "dark" | null) {
	document.documentElement.classList.toggle("dark", theme === "dark");
}

/** Applies the current system theme and follows changes. Returns a function that stops following. */
export async function followSystemTheme(): Promise<() => void> {
	const win = getCurrentWindow();
	apply(await win.theme());
	return win.onThemeChanged(({ payload }) => apply(payload));
}
