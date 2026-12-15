// System light/dark appearance, read from the native window (not the web view's
// prefers-color-scheme, which doesn't follow the system reliably inside the Tauri web view).
// The window is set to light or dark when the user chose one (Settings → Appearance, F029).
import { getCurrentWindow } from "@tauri-apps/api/window";
import { commands } from "./bindings";

function apply(theme: "light" | "dark" | null) {
	document.documentElement.classList.toggle("dark", theme === "dark");
}

// Not requestAnimationFrame: WebKit runs no frames for a hidden window, so it would never come.
const settle = () => new Promise<void>((r) => setTimeout(r, 30));

/** Applies the current system theme and follows changes. Returns a function that stops following.
 *  The window starts hidden; it is shown once the page has its theme (a moment after, for the
 *  styles to settle), so the first thing seen is never a white window turning dark (APP-02). */
export async function followSystemTheme(): Promise<() => void> {
	const win = getCurrentWindow();
	apply(await win.theme());
	void settle()
		.then(() => commands.showWindow())
		.catch(() => {});
	return win.onThemeChanged(({ payload }) => apply(payload));
}
