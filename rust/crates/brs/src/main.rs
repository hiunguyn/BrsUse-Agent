// `print!` and `println!` for this file and every module below. std's versions panic when stdout can't be written (a
// full disk, a quota, /dev/full), and the release profile turns that panic into an abort and a core dump; these report
// the error and exit 1, as main does for any other command error. A closed pipe still ends the CLI through SIGPIPE.
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::write_stdout(format_args!($($arg)*))
    };
}

macro_rules! println {
    () => {
        $crate::write_stdout(format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::write_stdout(format_args!("{}\n", format_args!($($arg)*)))
    };
}

mod agents;
mod browsers;
mod cli;
mod dsh;
mod http;
mod install;
mod jsonc;
mod legacy;
mod mcp;
mod method;
mod picker;
mod relay;
mod relay_api;
mod remote;
mod serve;
mod session;
mod setup;
mod show;

pub const VERSION: &str = match option_env!("BRS_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

/// Commands main dispatches itself, after its own argument handling; tools are not here because `brs <tool>
/// --help` is the tool parser's own. A help flag anywhere in one of these commands' arguments prints usage instead.
const COMMANDS: &[&str] = &[
    "version",
    "serve",
    "mcp",
    "install",
    "uninstall",
    "set",
    "restart",
    "pair",
    "extension",
    "status",
    "show",
    "runtime-switch",
    "tools",
];

/// Whether `command`'s arguments ask for help. A setup command or update would otherwise act on the flag, and
/// everything after `--` belongs to another program, so it is not a help request for brs.
fn asked_for_help(command: &str, args: &[String]) -> bool {
    COMMANDS.contains(&command) && args.iter().take_while(|arg| arg.as_str() != "--").any(|arg| arg == "--help" || arg == "-h")
}

const HELP: &str = "brs lets your AI agents use your real Chrome-family browser through the brs extension.

SETUP
  install                     Install brs, add it to your agents and connect the extension
    -a, --agent <name>...     Set up these agents without asking (claude, antigravity, codex, opencode, ...; '*' for
                              all, 'none' to print the MCP entry instead)
    -y, --yes                 Set up every agent found on this computer without asking
    --remote                  The browser is on another computer: open the relay to the network and print its
                              address and a pairing code
    --no-open                 Print the steps without opening anything
    --no-wait                 Don't wait for the extension to connect
    --wait-seconds <seconds>  How long to wait (default 180 in a terminal, 90 otherwise)
    --no-modify-path          Don't add brs to PATH
  extension                   Where to get the extension
  pair [--wait-seconds <s>]   Print a one-time pairing code and wait for the browser that redeems it
    --list                    Show paired browsers
    --revoke <browser>        Unpair a browser (its id, name or profile)
  set hostname <127.0.0.1|0.0.0.0>
                              Who can reach the relay: this computer only (default), or other computers too
  status [--json]             Setup, relay and extension state
  uninstall                   Remove brs from your agents, stop the relay and delete its files
  version                     Print the version

RUNNING
  serve                       Run the relay in the foreground (agents start it on demand)
  restart                     Restart the relay with this terminal's environment; agent tabs stay open
  mcp                         The MCP server agents run (stdio)
  tools                       List the browser tools
  show [tab] [--json]         Bring a tab waiting on you (a handoff) to the front; with no tab, the only one waiting
  <tool> [value]... [--arg value]...
                              Call a tool. `brs navigate https://example.com` opens a tab and prints its id
                              (\"tab\"); pass it to the rest: `brs snapshot --tab 12`, `brs click e12 --tab 12`,
                              `brs fill e5 hello --tab 12`, `brs tabs close --tab 12`.
                              Values fill the tool's main options (see `brs <tool> --help`)
    --tab <id>                The tab to act on: a tab id from navigate or `brs tabs`, or a chosen id like
                              `work-mail` from `tabs new`
    --json '<object>'         Arguments as one JSON object
    --output <path>           Where to save images (default: a temp file, printed)
  <tool> --help               The tool's options
  execute --file <script.js>  Run a JavaScript file (Playwright-style `page`, snapshot(), ref(), handoff(), brs.*);
                              --code '<js>' or a positional value runs inline code, --file - reads stdin.
                              It prints the tab it ended in; --tab <id> continues there
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Global flags may come before the tool name: `brs --tab 12 snapshot`.
    let (globals, mut args) = cli::split_globals(&args);
    if !globals.is_empty() && args.first().is_some_and(|a| !a.starts_with('-')) {
        let tail = args.split_off(1);
        args.extend(globals);
        args.extend(tail);
    } else if !globals.is_empty() {
        eprintln!("{} goes with a tool, e.g. `brs snapshot {}`. Run `brs --help`.", globals[0], globals.join(" "));
        std::process::exit(2);
    }
    let command = args.first().map(String::as_str).unwrap_or("--help");
    // `brs status | head` should end quietly, not panic on a closed pipe. The relay and the MCP server keep
    // SIGPIPE ignored: a peer that went away is an error to handle there.
    #[cfg(unix)]
    if command != "serve" && command != "mcp" {
        unsafe {
            libc::signal(libc::SIGPIPE, libc::SIG_DFL);
        }
    }
    let rest = args.get(1..).unwrap_or_default();
    let result = match command {
        "--help" | "-h" | "help" => {
            print!("{HELP}");
            Ok(0)
        }
        // `brs update --help` and the like print usage instead of acting. Tool commands parse `--help` themselves
        // (cli.rs), so they are not in COMMANDS.
        command if asked_for_help(command, rest) => {
            print!("{HELP}");
            Ok(0)
        }
        "--version" | "-v" | "version" => {
            println!("{VERSION}");
            Ok(0)
        }
        "serve" => serve::run(),
        "mcp" => mcp::run().map(|_| 0),
        "install" => install::install(rest),
        "uninstall" => install::uninstall(rest),
        "set" => remote::command(rest),
        "restart" => relay::stop().and_then(|_| relay::ensure()).map(|_| {
            println!("✓ The relay restarted");
            0
        }),
        "pair" => setup::pair(rest),
        "extension" => Ok(setup::extension()),
        "status" => setup::status(rest),
        "show" => show::command(rest),
        // Run by the TypeScript brs's updater once it installed this build (legacy.rs).
        "runtime-switch" => legacy::runtime_switch(rest),
        "tools" => Ok(cli::list()),
        tool if !tool.starts_with('-') => cli::call(tool, rest),
        other => {
            eprintln!("Unknown option {other}. Run `brs --help`.");
            Ok(2)
        }
    };
    let code = result.unwrap_or_else(|error| {
        eprintln!("brs: {error:#}");
        1
    });
    // A last line without a newline is still buffered; std's flush at exit would drop a failure to write it.
    if let Err(error) = std::io::Write::flush(&mut std::io::stdout()) {
        exit_unwritable(&error);
    }
    std::process::exit(code);
}

fn write_stdout(args: std::fmt::Arguments) {
    // Unit tests keep std's printing, which the test harness captures.
    if cfg!(test) {
        return std::print!("{args}");
    }
    if let Err(error) = std::io::Write::write_fmt(&mut std::io::stdout(), args) {
        exit_unwritable(&error);
    }
}

fn exit_unwritable(error: &std::io::Error) -> ! {
    // Not eprintln!: if stderr is gone too, that would panic and abort after all.
    let _ = std::io::Write::write_fmt(&mut std::io::stderr(), format_args!("brs: can't write output: {error}\n"));
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::{COMMANDS, asked_for_help};

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_owned()).collect()
    }

    /// Every command main dispatches itself stops at a help flag, wherever it appears, before acting.
    #[test]
    fn a_help_flag_short_circuits_every_command() {
        for command in COMMANDS {
            for words in [&["--help"][..], &["-h"][..], &["--check", "--help"][..], &["--help", "--check"][..]] {
                assert!(asked_for_help(command, &args(words)), "brs {command} {}", words.join(" "));
            }
        }
    }

    /// Tools parse `--help` themselves (cli.rs), and arguments after `--` belong to another program.
    #[test]
    fn tools_keep_their_own_help_and_a_separator_ends_the_scan() {
        for tool in ["navigate", "snapshot", "tabs", "execute", "settings"] {
            assert!(!COMMANDS.contains(&tool), "{tool} is a tool, not a command");
            assert!(!asked_for_help(tool, &args(&["--help"])), "{tool} parses its own --help");
        }
        assert!(!asked_for_help("install", &args(&["--", "--help"])));
        assert!(!asked_for_help("install", &args(&["--wait-seconds", "10"])));
        assert!(!asked_for_help("set", &args(&["hostname", "0.0.0.0"])));
    }
}
