import { fireEvent, screen } from "@testing-library/svelte";

/** Test helper: focuses a section's ? button and returns the text its tooltip shows. */
export async function helpText(about: string): Promise<string> {
	const button = screen.getByRole("button", { name: about });
	await fireEvent.focus(button);
	const id = button.getAttribute("aria-describedby");
	for (let i = 0; i < 40 && !(id && document.getElementById(id)); i++)
		await new Promise((r) => setTimeout(r, 10));
	const text = (id && document.getElementById(id)?.textContent?.trim()) || "";
	await fireEvent.blur(button);
	return text;
}
