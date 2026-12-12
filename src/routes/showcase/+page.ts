// The UI showcase is a development page only: the built app has no such route.
import { dev } from "$app/environment";
import { error } from "@sveltejs/kit";

export function load() {
	if (!dev) error(404, "Not found");
}
