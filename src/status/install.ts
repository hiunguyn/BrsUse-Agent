// The one-line brs installers (served at brs-use.dev/brs/install and install.ps1). This browser's own computer
// gets the lines for its system; another computer's relay is usually a Mac or Linux box, so it gets the shell ones.
const SHELL = "curl -fsSL https://brs-use.dev/brs/install | bash"
const POWERSHELL = "irm https://brs-use.dev/brs/install.ps1 | iex"

const windows = typeof navigator !== "undefined" && /Windows/i.test(navigator.userAgent)

/** One way to install brs: the line to run, and what step 1 says. */
export type InstallMethod = {
  command: string
  title: string
}

const curl: InstallMethod = { command: SHELL, title: "Run this in your terminal" }
const powershell: InstallMethod = { command: POWERSHELL, title: "Run this in PowerShell" }

/** Installs brs on this computer, the method that suits this system. */
export const installMethod = windows ? powershell : curl

/** Installs brs on another computer and opens its relay to this one. */
export const remoteInstallMethod: InstallMethod = { ...curl, command: `${SHELL} -s -- --remote` }

/** Installs brs on this computer. */
export const installCommand = installMethod.command
