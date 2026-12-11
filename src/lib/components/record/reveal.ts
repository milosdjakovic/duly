// The label for showing a vault file in the system's file manager.
export const revealLabel =
	typeof navigator !== "undefined" && navigator.userAgent.includes("Mac")
		? "Show in Finder"
		: "Show the file";
