<script lang="ts">
	import "../app.css";
	import { followSystemTheme } from "$lib/api/theme";

	let { children } = $props();

	$effect(() => {
		// Only in the app's window: in a browser (the UI showcase) the page picks its own theme.
		if (!("__TAURI_INTERNALS__" in window)) return;
		const stop = followSystemTheme();
		return () => void stop.then((unlisten) => unlisten());
	});
</script>

<!--
  Each screen draws its own title bar strip (see TitleBar.svelte): macOS uses an overlay title bar
  plus an empty unified toolbar (src-tauri/src/window.rs), so content starts at the top edge.
-->
<div class="relative min-h-0 flex-1">
	{@render children()}
</div>
