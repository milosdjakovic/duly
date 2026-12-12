// The `duly` install script for macOS and Linux (F047), run against a fake release on disk.
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const SCRIPT = join(__dirname, "..", "..", "install", "install.sh");
const unix = process.platform === "darwin" || process.platform === "linux";

/** The archive name this machine's install asks for, as the script works it out. */
function archive(): string {
	const os = process.platform === "darwin" ? "apple-darwin" : "unknown-linux-gnu";
	const arch = process.arch === "arm64" ? "aarch64" : "x86_64";
	return `duly-${arch}-${os}.tar.gz`;
}

/** A release folder (`latest/download` or `download/vX`) with a `duly` answering `version`. */
function release(root: string, where: string, version: string, checksum?: string, runs = true) {
	const dir = join(root, where);
	const stage = mkdtempSync(join(tmpdir(), "duly-stage-"));
	mkdirSync(dir, { recursive: true });
	// One that can't run here (built for a newer system) fails, like a loader error would.
	writeFileSync(join(stage, "duly"), runs ? `#!/bin/sh\necho 'duly ${version}'\n` : "#!/bin/sh\nexit 127\n");
	chmodSync(join(stage, "duly"), 0o755);
	execFileSync("tar", ["-czf", join(dir, archive()), "-C", stage, "duly"]);
	const sum = checksum ?? createHash("sha256").update(readFileSync(join(dir, archive()))).digest("hex");
	writeFileSync(join(dir, `${archive()}.sha256`), `${sum}  ${archive()}\n`);
}

function install(root: string, env: Record<string, string>) {
	return spawnSync("sh", [SCRIPT], {
		env: { PATH: process.env.PATH ?? "", HOME: env.HOME ?? root, DULY_DOWNLOAD_URL: `file://${root}`, ...env },
		encoding: "utf8",
	});
}

describe.runIf(unix)("install.sh", () => {
	// scenario: AGENT-10
	it("installs the latest duly into ~/.local/bin, checked, and says if that isn't on the PATH", () => {
		const root = mkdtempSync(join(tmpdir(), "duly-release-"));
		release(root, "latest/download", "1.2.3");
		const home = mkdtempSync(join(tmpdir(), "duly-home-"));
		const r = install(root, { HOME: home });
		expect(r.status, r.stderr).toBe(0);
		expect(r.stdout).toContain(`Installed duly 1.2.3 at ${home}/.local/bin/duly.`);
		expect(r.stdout).toContain("isn't on your PATH yet");
		expect(execFileSync(join(home, ".local/bin/duly"), ["--version"], { encoding: "utf8" })).toBe("duly 1.2.3\n");
	});

	// scenario: AGENT-10
	it("a wrong checksum installs nothing", () => {
		const root = mkdtempSync(join(tmpdir(), "duly-release-"));
		release(root, "latest/download", "1.2.3", "0".repeat(64));
		const dir = join(mkdtempSync(join(tmpdir(), "duly-bin-")), "bin");
		const r = install(root, { DULY_INSTALL_DIR: dir });
		expect(r.status).toBe(1);
		expect(r.stderr).toContain("checksum doesn't match");
		expect(existsSync(join(dir, "duly"))).toBe(false);
	});

	// scenario: AGENT-10
	it("a duly that can't run on this system installs nothing and keeps the one there", () => {
		const root = mkdtempSync(join(tmpdir(), "duly-release-"));
		release(root, "latest/download", "3.0.0", undefined, false);
		const dir = mkdtempSync(join(tmpdir(), "duly-bin-"));
		writeFileSync(join(dir, "duly"), "old");
		const r = install(root, { DULY_INSTALL_DIR: dir });
		expect(r.status).toBe(1);
		expect(r.stderr).toContain("doesn't run on this system");
		expect(readFileSync(join(dir, "duly"), "utf8")).toBe("old");
	});

	// scenario: AGENT-10
	it("installs a chosen version into a chosen folder, replacing the one there", () => {
		const root = mkdtempSync(join(tmpdir(), "duly-release-"));
		release(root, "latest/download", "2.0.0");
		release(root, "download/v1.0.0", "1.0.0");
		const dir = mkdtempSync(join(tmpdir(), "duly-bin-"));
		writeFileSync(join(dir, "duly"), "old");
		const r = install(root, { DULY_INSTALL_DIR: dir, DULY_VERSION: "v1.0.0", PATH: `${dir}:${process.env.PATH}` });
		expect(r.status, r.stderr).toBe(0);
		expect(r.stdout).toContain("Installed duly 1.0.0");
		expect(r.stdout).not.toContain("isn't on your PATH");
		expect(execFileSync(join(dir, "duly"), ["--version"], { encoding: "utf8" })).toBe("duly 1.0.0\n");
	});
});
