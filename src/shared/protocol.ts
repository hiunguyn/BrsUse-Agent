// Messages between the extension's pages (onboarding.html, settings.html) and the background service worker. The page holds
// one `chrome.runtime.connect({ name: STATUS_PORT })` port and watches the relay connection through it.

import type { PageStatus } from "../agent-relay/protocol"

/** The link to the brs relay, which runs agent sessions for the brs MCP server and CLI. */
export type AgentRelayStatus =
  /** No relay is running yet; the CLI or MCP server starts one on demand. */
  | "offline"
  | "connecting"
  | "connected"
  /** brs in another browser or profile holds the relay's connection. */
  | "conflict"
  /** The relay speaks another protocol version; updating both fixes it. */
  | "incompatible"
  /** Not paired with this relay yet: it needs a code from `brs pair`. */
  | "unpaired"
  /** The relay didn't pair: a wrong or used code, a revoked browser, an older relay, or a program posing as one. */
  | "untrusted"

/** What the next connection pairs with: this browser's token for the relay, a code to exchange for one, or nothing. */
export type PairingSource = "token" | "code" | "none"

export type AgentRelayState = {
  status: AgentRelayStatus
  pairing: PairingSource
  /** Tabs agents use, with their page status when an agent is working or waiting for the user. */
  tabs: { tabId: number; status?: PageStatus }[]
  /** Settings the connected relay's environment variables fix (BRS_AGENT_WINDOW, …). */
  overrides?: RelayOverrides
  /** With status "incompatible": which side is behind, when the relay said (its protocol range, or the 4003 reason). */
  skew?: ProtocolSkew
  /** The relay refused the last pairing code (wrong, used, expired, or too many tries). */
  codeRejected?: boolean
  /** Install wrote a code into this unpacked build, so it pairs with this computer's relay by itself. */
  unpacked?: boolean
  /** Where the extension connects, `localhost:port` or `host:port`, and whether that's another computer. */
  relay: { address: string; remote: boolean }
  /** What the connected relay calls this browser; agents pass `id` to use it when several are connected. */
  browser?: { id: string; name: string }
}

/** chrome.storage.local, set on the status page: this browser's name for agents. Unset: "<browser> on <computer>". */
export const BROWSER_NAME_KEY = "browserName"

/** chrome.storage.local, set on the status page: a relay on another computer, `host` or `host:port`. Unset: this one. */
export const RELAY_ADDRESS_KEY = "agentRelayAddress"
export type RelayAddress = { host: string; port?: number }
/**
 * A typed or stored relay address (`100.64.0.2`, `devbox.tailnet.ts.net:19988`, `[fd7a::1]`, an optional `ws://`), or
 * undefined when it isn't one. Empty means this computer: `{ host: "127.0.0.1" }`.
 */
export function relayAddress(input: unknown): RelayAddress | undefined {
  if (input === undefined || input === null) return { host: "127.0.0.1" }
  if (typeof input !== "string") return undefined
  const value = input.trim().replace(/^wss?:\/\//i, "").replace(/\/(extension)?$/, "")
  if (value === "") return { host: "127.0.0.1" }
  try {
    const url = new URL(`ws://${value}`)
    if (url.username || url.password || url.pathname !== "/" || url.search || url.hash || !url.hostname) return undefined
    // This computer, however it's written.
    const host = url.hostname === "localhost" || url.hostname === "[::1]" ? "127.0.0.1" : url.hostname
    return url.port ? { host, port: Number(url.port) } : { host }
  } catch {
    return undefined
  }
}

/** update-cli: this extension is newer than the relay; update-extension: it's older than the relay supports. */
export type ProtocolSkew = "update-cli" | "update-extension"

/** chrome.runtime.sendMessage request from an extension page; the worker answers with `{ text }`. */
export const AGENT_DIAGNOSTICS = "agents.diagnostics"

/** chrome.storage.local, set on the status page: where agents open new tabs, "current" (default) or "separate". */
export const AGENT_WINDOW_KEY = "agentTabsWindow"
export type AgentWindowPlacement = "current" | "separate"
export const agentWindowPlacement = (value: unknown): AgentWindowPlacement => (value === "separate" ? "separate" : "current")

// The status page's other settings, all in chrome.storage.local. Each applies from the moment it changes (new tabs,
// the next cleanup, the next handoff or input); a missing or unknown value reads as the default.

/** How agent tabs are grouped: one shared group for every agent (default), one group per agent session, or none. */
export const AGENT_GROUPING_KEY = "agentTabsGrouping"
export type AgentGrouping = "session" | "shared" | "none"
export const agentGrouping = (value: unknown): AgentGrouping => (value === "session" || value === "none" ? value : "shared")

/** Whether brs collapses agent groups by itself: "auto" (default), or "off" to leave each group as the user set it. */
export const AGENT_GROUP_COLLAPSE_KEY = "agentTabsGroupCollapse"
export type AgentGroupCollapse = "auto" | "off"
export const agentGroupCollapse = (value: unknown): AgentGroupCollapse => (value === "off" ? "off" : "auto")

/** Minutes an agent tab may sit untouched before it closes; 0 never closes them automatically. */
export const IDLE_MINUTES_KEY = "tabCleanupIdleMinutes"
export const DEFAULT_IDLE_MINUTES = 10
export const idleMinutesSetting = (value: unknown): number =>
  typeof value === "number" && Number.isFinite(value) && value >= 0 ? value : DEFAULT_IDLE_MINUTES

/** Whether the relay sends human-like input (curved paths, paced keys): "on" (default) or "off". */
export const HUMAN_INPUT_KEY = "humanInput"
export type HumanInput = "on" | "off"
export const humanInput = (value: unknown): HumanInput => (value === "off" ? "off" : "on")

/** Whether tabs agents open are muted: "on", or "off" (default). */
export const MUTE_TABS_KEY = "muteTabs"
export type MuteTabs = "on" | "off"
export const muteTabs = (value: unknown): MuteTabs => (value === "on" ? "on" : "off")

/** When a handoff shows a system notification: only on a recorded tab (default), or on every handoff. */
export const HANDOFF_NOTIFICATIONS_KEY = "handoffNotifications"
export type HandoffNotifications = "recording" | "always"
export const handoffNotifications = (value: unknown): HandoffNotifications => (value === "always" ? "always" : "recording")

/** Whether `tabs.borrowActive` skips the in-page Allow/Deny prompt: "on", or "off" (default). */
export const AUTO_APPROVE_BORROW_KEY = "autoApproveBorrow"
export type AutoApproveBorrow = "on" | "off"
export const autoApproveBorrow = (value: unknown): AutoApproveBorrow => (value === "on" ? "on" : "off")

/** brs Labs: experimental features, each "off" unless the user turns it on. pdf: agents can save pages as PDF. */
export const LABS_PDF_KEY = "labsPdf"
export type LabToggle = "on" | "off"
export const labToggle = (value: unknown): LabToggle => (value === "on" ? "on" : "off")

/** The settings the relay applies, sent to it after pairing and whenever they change (the `settings` event). */
export type RelaySettings = { humanInput: HumanInput; labs: { pdf: LabToggle } }

/** Settings the relay's environment fixes, whatever the status page says (the relay's `relay.settings` answer). */
export type RelayOverrides = { agentWindow?: "current" | "separate"; humanInput?: HumanInput }

export const STATUS_PORT = "brs.status"

export type ToStatusPage =
  | { type: "agents"; state: AgentRelayState }
  | { type: "pairing.link.result"; ok: boolean }
  /** The outcome of `relay.connect`: the status the new connection settled on, or why nothing was tried. */
  | { type: "relay.result"; status: AgentRelayStatus | "invalid-address" | "invalid-code"; address?: string }
export type FromStatusPage =
  /** Save the relay address (empty or localhost: this computer) and, when given, a pairing code; reconnect and report how it went. */
  | { type: "relay.connect"; address: string; code: string }
  | { type: "agents.reconnect" }
  | { type: "tabs.cleanup" }
  /** A one-time code from install's link (welcome.html#code=…), and the relay port when it isn't 19988. */
  | { type: "pairing.link"; code: string; port?: number }
