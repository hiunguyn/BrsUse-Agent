<div align="center">

<img src="public/icons/icon-128.png" width="96" height="96" alt="BrsUse Agent icon" />

# BrsUse Agent (`brs`)

**Let your AI coding agents drive your real Chrome-family browser — with your logins, extensions, and open tabs already there.**

[![Version](https://img.shields.io/badge/version-1.0.0-093162?style=flat-square)](https://github.com/hiunguyn/BrsUse-Agent/releases)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-1f6feb?style=flat-square)](https://github.com/hiunguyn/BrsUse-Agent/releases)
[![Extension](https://img.shields.io/badge/Chrome%20MV3-125%2B-2ea043?style=flat-square)](#1-install-the-browser-extension)
[![License](https://img.shields.io/badge/license-MIT-6e7681?style=flat-square)](package.json)

**English** · [Tiếng Việt](README-vi.md)

</div>

---

## Why BrsUse Agent?

Most browser automation tools launch an empty, stripped-down headless browser — forcing your AI agent through endless login walls, missing cookies, and broken sessions.

**BrsUse Agent** connects your agents (**Claude Code, Antigravity, Codex, OpenCode, Cursor, VS Code, Windsurf, Gemini CLI, and 25+ more**) directly to the **real browser you already use**:

- **Real Sessions, Zero Re-login** — Works in your existing Chrome, Brave, Edge, Vivaldi, Opera, or Chromium profile. Cookies, SSO sessions, extensions, and local state are already there.
- **Built for AI Tokens (3 Inspection Modes)** — Compact element outlines (`compact` with persistent `e*` refs + `diff`/`delta`/`find`), Playwright ARIA trees (`aria`), and CDP DOM snapshots (`dom_snapshot` supporting **closed Shadow DOM** & layout bounds).
- **Code Mode & Full-Tool Mode** — Run multi-step Playwright-style scripts inside a sandboxed **QuickJS** engine (`execute`) in a single call, or call any of the 27+ browser tools directly from CLI or MCP.
- **Human-in-the-Loop (`handoff` & `demonstrate`)** — Agents automatically pause and hand control back to you for logins, 2FA, passkeys, payments, or CAPTCHAs — or record your actions into selectors with `demonstrate`.
- **Rich Capture & Labs PDF** — Screenshots, pixel diffs, secret-redacted network logs, console capture, CDP tab video recording (`.mkv`), and optional print-layout PDF export (`pdf`).
- **Safe Tab Ownership & Borrow Flow** — Agents work in isolated background tabs grouped neatly, and only touch your active tab if you explicitly ask (`borrow_active` → `release`).
- **Cross-Platform & Remote/WSL Ready** — Native `brs` binaries for Linux, Windows, and macOS, plus `--remote` pairing for WSL2, SSH, Docker, or remote dev boxes.

---

## Quick Install

### 1. Install the Browser Extension

1. Download **`brs-extension.zip`** from the [Latest Release](https://github.com/hiunguyn/BrsUse-Agent/releases/latest) (or use the local `dist/` folder if building from source).
2. Open `chrome://extensions` (or `brave://extensions`, `edge://extensions`) in your Chrome-family browser (Chromium 125+).
3. Turn on **Developer mode** (top-right toggle).
4. Drag and drop `brs-extension.zip` onto the page — or unzip it and click **Load unpacked**.

### 2. Install the `brs` CLI

Run a single command to download the verified binary for your OS, add it to `PATH`, configure your AI agents, and pair the extension:

**Linux / macOS:**

```bash
curl -fsSL https://raw.githubusercontent.com/hiunguyn/BrsUse-Agent/master/install.sh | bash
```

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/hiunguyn/BrsUse-Agent/master/install.ps1 | iex
```

<details>
<summary><b>Manual archive install (without installer script)</b></summary>

Download from [GitHub Releases](https://github.com/hiunguyn/BrsUse-Agent/releases/latest):

- **Linux (x64):**
  ```bash
  mkdir -p ~/.local/bin
  curl -fsSL https://github.com/hiunguyn/BrsUse-Agent/releases/latest/download/brs-linux-x64.tar.gz \
    | tar -xz -C ~/.local/bin
  chmod +x ~/.local/bin/brs
  ~/.local/bin/brs install
  ```
- **macOS (Apple Silicon — M1/M2/M3/M4):**
  ```bash
  mkdir -p ~/.local/bin
  curl -fsSL https://github.com/hiunguyn/BrsUse-Agent/releases/latest/download/brs-macos-arm64.tar.gz \
    | tar -xz -C ~/.local/bin
  chmod +x ~/.local/bin/brs
  ~/.local/bin/brs install
  ```
- **macOS (Intel x64):**
  ```bash
  mkdir -p ~/.local/bin
  curl -fsSL https://github.com/hiunguyn/BrsUse-Agent/releases/latest/download/brs-macos-x64.tar.gz \
    | tar -xz -C ~/.local/bin
  chmod +x ~/.local/bin/brs
  ~/.local/bin/brs install
  ```
- **Windows (PowerShell):**
  ```powershell
  $dir = "$env:USERPROFILE\.local\bin"
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  Invoke-WebRequest "https://github.com/hiunguyn/BrsUse-Agent/releases/latest/download/brs-windows-x64.zip" -OutFile "$env:TEMP\brs.zip"
  Expand-Archive "$env:TEMP\brs.zip" -DestinationPath $dir -Force
  Remove-Item "$env:TEMP\brs.zip"
  if (($env:Path -split ';') -notcontains $dir) { $env:Path = "$dir;$env:Path" }
  & "$dir\brs.exe" install
  ```

</details>

### 3. Connect Your Agents & Browser

`brs install` opens an interactive picker prioritizing **Claude Code**, **Antigravity**, and **Codex** (plus 30+ other agents — use Space/Tab to select, Enter to confirm), registers the MCP server, adds `brs` to `PATH`, and pairs with the extension automatically.

- **Same OS (standard Chrome/Brave/Edge profile):** `brs install` opens the extension's onboarding page and auto-pairs in seconds.
- **WSL2 + Windows Browser / Custom `--user-data-dir`:** Run `brs pair`, copy the 8-character pairing code, open **BrsUse Agent → Extension options** in your browser, paste the code, and click **Connect**.
- **Verify connection:**

```bash
brs status
```

---

## Core Features

### 1. Three Page-Reading Modes (`snapshot`)

Instead of dumping raw megabytes of HTML into your LLM context, `snapshot` adapts to what the task needs:

| Mode | Call | Best For | Key Capabilities |
|---|---|---|---|
| **`compact`** *(default)* | `snapshot()` | Everyday navigation & actions | Persistent `e*` refs (`e1`, `e12`), auto-scopes to `<main>`/modal, nested iframes (`MAX_FRAMES=8`), `diff`, `delta`, `find`, `interactive`, `scope: "viewport"` |
| **`aria`** | `snapshot({ mode: "aria" })` | Full semantic accessibility audits | Playwright AI-mode full ARIA tree (`a*` refs), supports `within` selector & `depth` |
| **`dom_snapshot`** | `snapshot({ mode: "dom_snapshot" })` | Web components & visual geometry | Raw CDP `DOMSnapshot.captureSnapshot` with 16 computed styles, layout bounding boxes, **closed Shadow DOM**, and OOPIF |

### 2. Sandboxed Code Mode (`execute`)

Run an entire multi-step workflow inside an embedded **QuickJS** runtime (`brs` MCP exposes `execute`, `status`, `tabs` by default):

```js
await page.goto("https://example.com");
const ui = await snapshot({ interactive: true });
await ref("e4").fill("hello@example.com");
await ref("e5").click();
await page.waitForLoadState("load");
return { url: page.url(), title: await page.title(), diff: await snapshot({ diff: true }) };
```

Globals available in `execute`:
- `page` — Playwright-style API (`goto`, `url`, `title`, `content`, `evaluate`, `locator`, `getByRole`/`Text`/`Label`/`Placeholder`, `frameLocator`, `keyboard`, `mouse`, `screenshot`, `pdf`, `goBack`/`Forward`/`reload`, `close`)
- `snapshot(options?)` & `ref("e12")` — Compact/ARIA/DOM snapshots and ref locators
- `context` — `newPage()`, `pages()`
- `handoff(message, opts?)` & `demonstrate(message)` — Interactive user handoff/recording
- `screenshotWithLabels()`, `screenshotDiff({ baseline })`
- `network.*`, `pageConsole.*`, `webmcp.*`, `files.*`, `state` (persists JSON across `execute` calls on the same tab), and `brs.<tool>(args)`

### 3. Capture, Observability & Labs PDF

- **Visual verification:** `screenshot` (viewport, `fullPage`, element ref/selector, or CSS `clip` rect) & `screenshot_diff` (pixel diff against a baseline PNG).
- **Network & Console:** `network` captures HTTP requests/responses with automatic secret redaction; `console` captures browser logs and uncaught exceptions.
- **Video Recording:** `recording` records any background or foreground tab via CDP screencast into `.mkv` (supports `ffmpeg` transcoding when installed).
- **Save Pages as PDF (Labs):** Enable **Save pages as PDF** in the extension's Options page (`settings.html`) and restart your agent to unlock `pdf` / `page.pdf({ path })` using Chrome's print layout (`Page.printToPDF`).

### 4. Human-in-the-Loop & Browser Guardrails

- **`handoff`:** Pauses agent execution on logins, 2FA, passkeys, payment screens, or unsolved CAPTCHAs, notifies you, and lets you finish manually before resuming.
- **`demonstrate`:** Records your real clicks, selects, and non-password form fills so the agent learns your workflow.
- **Security built in:** WebSocket origin allowlist (`UNPACKED_EXTENSION_ID` + `BRS_EXTENSION_ORIGINS`), local ECDH P-256 pairing (`brs-pairing-v3`), strict loopback host checks, and automatic CDP guardrails blocking destructive storage clears or restricted `chrome://` / Chrome Web Store URLs.

### 5. Extension Options (`settings.html`)

Configure how agents behave directly in **BrsUse Agent → Extension options**:
- **Tab placement & cleanup:** Open in current/new window, tab grouping & auto-collapse, auto-close idle tabs (`idleMinutes`), mute agent tabs, and handoff notifications.
- **Human-like input (`humanInput`):** Smooth pointer movement and typing cadence when needed.
- **Labs:** Toggle experimental `Save pages as PDF`.
- **Advanced:** Custom relay address (`localhost:19988` or `--remote` server) and manual pairing management.

---

## Complete CLI Reference

### Setup & Daemon Commands

| Command | Description |
|---|---|
| `brs install [flags]` | Set up `brs` binary, configure MCP in selected AI agents, and pair browser extension |
| `brs pair` | Print a one-time 8-character pairing code (10 min TTL) and wait for the browser to connect |
| `brs pair --list` | Show all currently paired browsers and last-seen times |
| `brs pair --revoke <browser>` | Unpair a browser by its id, name, or profile |
| `brs status [--json]` | Inspect relay status, connected browsers, pairing state, open agent tabs, and configured agents |
| `brs extension` | Print extension loading instructions (`dist/`) |
| `brs set hostname <127.0.0.1\|0.0.0.0>` | Restrict relay to localhost (default) or listen for remote connections |
| `brs serve` | Run the relay server in the foreground (normally auto-started on demand) |
| `brs restart` | Restart the background relay while keeping open agent tabs intact |
| `brs mcp` | Start the stdio MCP server used by AI coding agents |
| `brs tools` | List all registered browser tools and descriptions |
| `brs show [tab] [--json]` | Bring a tab waiting on a user handoff to the front |
| `brs uninstall` | Remove `brs` from configured agents, stop relay, and clean up installed files |
| `brs version` / `--version` | Print installed `brs` version |

**Common `brs install` flags:**
- `-a, --agent <name>...` — Non-interactive agent setup (`claude`, `antigravity`, `codex`, `opencode`, `cursor`, `vscode`, `windsurf`, `gemini`, `*` for all, `none` to print stdio MCP snippet)
- `-y, --yes` — Configure all detected agents without prompting
- `--remote` — Open relay for a browser running on another machine and print address + pairing code
- `--no-open`, `--no-wait`, `--wait-seconds <sec>`, `--no-modify-path`

### Running Tools Directly from CLI

Any browser tool can also be called straight from your terminal (`brs <tool> --help` for full flags):

```bash
brs navigate https://news.ycombinator.com          # Opens background tab, prints tab ID
brs snapshot --tab 12 --interactive                # Compact interactive outline with refs
brs click e15 --tab 12                             # Click snapshot ref e15
brs fill e3 "rust browser automation" --tab 12     # Fill input ref e3
brs screenshot --tab 12 --output page.png          # Save screenshot to page.png
brs execute --tab 12 --code "return await page.title()"
brs tabs close --tab 12                            # Close agent tab
```

Global tool flags: `--tab <id>`, `--json '<object>'`, `--output <path>`.

### Browser Tools Catalog

<details>
<summary><b>All 27 built-in tools (+ Labs <code>pdf</code>)</b></summary>

| Category | Tools | Purpose |
|---|---|---|
| **Session & Tabs** | `status`, `tabs`, `navigate`, `show` | Relay health, list/open/close/group/borrow/release tabs, navigate URLs |
| **Inspection** | `snapshot`, `eval`, `webmcp` | Compact/ARIA/DOM snapshots, page JS evaluation, WebMCP (`navigator.modelContext`) calls |
| **Interaction** | `click`, `fill`, `type`, `press`, `select`, `hover`, `drag`, `scroll`, `dialog`, `upload`, `wait_for`, `emulate` | Trusted input actions, drag-and-drop, file uploads, JS dialogs, wait conditions, viewport/device emulation |
| **Capture** | `screenshot`, `screenshot_diff`, `network`, `console`, `recording`, `pdf` *(Labs)* | Images, pixel diffs, redacted network capture, console logs, `.mkv` video recording, PDF export |
| **Human & Scripting** | `handoff`, `demonstrate`, `settings`, `execute` | Pause for user action, record user flow, read/update settings, run sandboxed QuickJS script |

</details>

---

## Supported Browsers & Agents

- **Browsers (Chromium 125+):** Google Chrome (Stable/Beta/Canary/Unstable), Brave, Microsoft Edge, Chromium, Vivaldi, Opera, Helium, Dia, Comet.
- **Agents (`brs install`):** Claude Code, Antigravity, Codex, OpenCode, Cursor, VS Code, Windsurf, Claude Desktop, Gemini CLI, Zed, Cline, Roo Code, Kilo Code, Goose, Amp, Kiro, Factory Droid, GitHub Copilot CLI, Warp, LM Studio, Qwen Code, Kimi Code CLI, Augment, Junie, CodeBuddy, Cortex, DSH, Hermes, Grok, Mistral Vibe, Qoder, Pi, WorkBuddy, Trae CN.

---

## Build from Source

Requires [Bun](https://bun.sh) (`>=1.4`) and [Rust](https://rustup.rs) (Edition 2024):

```bash
# Install JS deps, build extension into dist/, and compile Rust CLI binary
bun run setup
```

Built outputs:
- **Extension:** `dist/` (`manifest.json`, `background.js`, `content.js`, UI pages & icons)
- **CLI Binary:** `rust/target/debug/brs` (or `cd rust && cargo build --release -p brs`)

Run tests:

```bash
bun run typecheck && bun test
cd rust && cargo test --workspace
```
