//! MiniUtils — mini-app hub for the desktop (Linux and Windows). See ARCHITECTURE.md.

// On Windows, the release build does not open a console window along with the app (see `console`).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod apps;
mod autostart;
mod core;
mod hub;
mod instance;
mod library;
mod mascot;
mod popup;
mod providers;
mod skin;
mod store;
mod tray;
mod ui;

/// Width of the option column in [`help`].
const HELP_COLUMN: usize = 24;

/// Text of `--help`, in the interface language (without the store part, which is
/// `store::USAGE`). Every option here must appear in the README (see the test
/// `readme_mentions_every_option`).
fn help() -> String {
    let mut out = String::new();
    out.push_str(tr!("usage:"));
    out.push('\n');
    for line in [
        tr!("miniutils [--hidden] [--toggle] [--tab <name>] [--plugin-dev <folder>]"),
        tr!("miniutils --import-mascot <folder>"),
        tr!("miniutils --check-mascot <folder or .toml>"),
        "miniutils --quit",
        "miniutils --dirs",
        "miniutils --version",
    ] {
        out.push_str("  ");
        out.push_str(line);
        out.push('\n');
    }
    out.push('\n');
    for (flag, desc) in [
        ("--hidden", tr!("starts in the tray only (for autostart)")),
        ("--toggle", tr!("hides the window if it is open, shows it otherwise (for a\nkeyboard shortcut); with --tab, shows it on that page")),
        (
            tr!("--tab <name>"),
            tr!("opens on a panel page (by its name or the name of an app on it,\ne.g. General, docker), on apps (settings) or on store"),
        ),
        (
            tr!("--plugin-dev <folder>"),
            tr!("loads the plugin in the folder (enabled, on the 1st page) and reloads it\non save; view and script errors go to the terminal. Repeat it to load\nseveral folders"),
        ),
        (
            "--import-mascot",
            tr!("copies the PNG sheets (Name_Animation_N.png) in the folder and its\nsubfolders to the mascots folder, one mascot per character"),
        ),
        (
            "--check-mascot",
            tr!("checks a mascot without installing it (a folder of PNG sheets or a\n.toml): moods, walking, theme and free actions"),
        ),
        (
            "--quit",
            tr!("closes the running MiniUtils as Quit in the tray menu does (the window\nand the configuration are saved); used by the installers"),
        ),
        ("--dirs", tr!("where the local apps, the themes/skins/backdrops/mascots,\nthe configuration and the logs are")),
        ("--version", tr!("shows the version (also in Settings › System)")),
    ] {
        out.push_str("  ");
        out.push_str(flag);
        let mut lines = desc.lines();
        let width = flag.chars().count() + 2;
        if width < HELP_COLUMN {
            out.push_str(&" ".repeat(HELP_COLUMN - width));
            out.push_str(lines.next().unwrap_or(""));
        }
        for l in lines {
            out.push('\n');
            out.push_str(&" ".repeat(HELP_COLUMN));
            out.push_str(l);
        }
        out.push('\n');
    }
    out.truncate(out.trim_end().len());
    out
}

/// Answer to `--dirs`: the real paths on this system.
fn dirs_text() -> String {
    let logs = core::os::log_dir().map_or_else(|| tr!("(no folder)").to_string(), |d| d.display().to_string());
    let lines = [
        (tr!("local apps:"), core::plugins::dir().display().to_string(), tr!("(one app per folder, named after the id in manifest.toml)").to_string()),
        (tr!("app data:"), core::appdata::root().display().to_string(), tr!("(one folder per app: what it stores; see [data] in APPS.md)").to_string()),
        (
            tr!("appearance:"),
            skin::user::dir().display().to_string(),
            tr!(
                "({}/, {}/ and {}/, one .toml each, examples in the repository;\n{}/, one folder of PNG sheets per mascot: --import-mascot)",
                skin::user::THEMES,
                skin::user::SKINS,
                skin::user::BACKDROPS,
                mascot::pack::DIR
            ),
        ),
        (tr!("configuration:"), core::config::Config::path().display().to_string(), String::new()),
        (tr!("logs:"), logs, String::new()),
    ];
    let column = lines.iter().map(|(label, _, _)| label.chars().count()).max().unwrap_or(0) + 1;
    let mut out = String::new();
    for (label, path, note) in lines {
        out.push_str(label);
        out.push_str(&" ".repeat(column - label.chars().count()));
        out.push_str(&path);
        out.push('\n');
        for l in note.lines() {
            out.push_str(&" ".repeat(column));
            out.push_str(l);
            out.push('\n');
        }
    }
    out.truncate(out.trim_end().len());
    out
}

/// What the command line asks for (see [`parse_args`]). Without `command`, the app opens.
#[derive(Debug, Default, PartialEq)]
struct Cli {
    /// `--hidden`: in the tray only (autostart).
    hidden: bool,
    /// `--toggle`: hide the window if it is open (a keyboard shortcut).
    toggle: bool,
    /// `--tab <name>`: the page to open on.
    tab: Option<String>,
    /// `--plugin-dev <folder>`, as given (it may repeat).
    dev_dirs: Vec<String>,
    /// A command that answers on the terminal and opens no window.
    command: Option<OneShot>,
}

/// The commands of [`Cli::command`].
#[derive(Debug, PartialEq)]
enum OneShot {
    Help,
    Version,
    Dirs,
    Quit,
    ImportMascot(String),
    CheckMascot(String),
}

/// Reads the options (the store ones are read before, by `store::run_cli`). A missing value or
/// an unknown option is an error, with the text to show.
fn parse_args(args: &[String]) -> Result<Cli, String> {
    // --help and --version win over anything else on the line
    if args.iter().any(|a| a == "-h" || a == "--help") {
        return Ok(Cli { command: Some(OneShot::Help), ..Cli::default() });
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        return Ok(Cli { command: Some(OneShot::Version), ..Cli::default() });
    }
    let mut cli = Cli::default();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        // the value of an option: the next argument, unless it is another option
        let mut value = |missing: &str| it.next().filter(|v| !v.starts_with("--")).cloned().ok_or_else(|| missing.to_string());
        let command = match arg.as_str() {
            "--hidden" => {
                cli.hidden = true;
                None
            }
            "--toggle" => {
                cli.toggle = true;
                None
            }
            "--tab" => {
                cli.tab = Some(value(tr!("--tab <name>: missing the page name"))?);
                None
            }
            "--plugin-dev" => {
                cli.dev_dirs.push(value(tr!("--plugin-dev <folder>: missing the plugin folder"))?);
                None
            }
            "--dirs" => Some(OneShot::Dirs),
            "--quit" => Some(OneShot::Quit),
            "--import-mascot" => Some(OneShot::ImportMascot(value(tr!("--import-mascot <folder>: missing the folder with the PNG sheets"))?)),
            "--check-mascot" => Some(OneShot::CheckMascot(value(tr!("--check-mascot <folder or .toml>: missing the mascot to check"))?)),
            _ => return Err(tr!("unknown option: {} (see miniutils --help)", arg)),
        };
        if let Some(command) = command {
            if cli.command.is_some() {
                return Err(tr!("only one of --dirs, --quit, --import-mascot and --check-mascot at a time").to_string());
            }
            cli.command = Some(command);
        }
    }
    Ok(cli)
}

/// Runs a command that opens no window; the result is the exit code.
fn run_command(command: &OneShot) -> i32 {
    match command {
        OneShot::Help => println!("{}\n\n{}", help(), store::USAGE),
        OneShot::Version => println!("miniutils {}", core::about::version_line()),
        // where things are (for someone adding an app by hand, or an agent about to create one)
        OneShot::Dirs => println!("{}", dirs_text()),
        // the installers close the running app this way before replacing it
        OneShot::Quit => {
            if !instance::notify_quit() {
                eprintln!("{}", tr!("MiniUtils is not open"));
                return 1;
            }
        }
        // imported mascot (PNG sheets): copies it to the mascots folder
        OneShot::ImportMascot(src) => {
            let root = skin::user::dir().join(mascot::pack::DIR);
            match mascot::pack::import(std::path::Path::new(src), &root) {
                Ok(out) => {
                    for l in &out.lines {
                        println!("{l}");
                    }
                    println!("{}", tr!("in {}", root.display()));
                    // the running hub rereads the appearance, where the mascots are
                    if instance::notify_plugins_changed() {
                        println!("{}", tr!("MiniUtils reloaded the mascots"));
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    return 2;
                }
            }
        }
        // what a mascot has (the same report as the Mascots app)
        OneShot::CheckMascot(p) => match mascot::check::path(std::path::Path::new(p)) {
            Ok(r) => print!("{}", r.text()),
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        },
    }
    0
}

fn main() -> anyhow::Result<()> {
    // live-preview (development only): the interface is interpreted at run time, and the
    // ComponentContainer of hub.slint is still an experimental feature (see ui/build.rs)
    #[cfg(feature = "live-preview")]
    // SAFETY: first line of `main`, before any other thread exists
    unsafe {
        std::env::set_var("SLINT_ENABLE_EXPERIMENTAL_FEATURES", "1")
    };
    #[cfg(windows)]
    console::attach();
    // command-line output follows the system language; the window uses the config (Hub::new)
    core::i18n::set(core::i18n::Language::from_setting("auto"));
    let args: Vec<String> = std::env::args().skip(1).collect();
    // plugin store (command line): opens no window or tray
    if let Some(code) = store::run_cli(&args) {
        std::process::exit(code);
    }
    let cli = parse_args(&args).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2);
    });
    if let Some(command) = &cli.command {
        std::process::exit(run_command(command));
    }
    // --plugin-dev may come more than once: one folder each
    let mut dev_dirs = Vec::new();
    for dir in &cli.dev_dirs {
        let dir = std::fs::canonicalize(dir).unwrap_or_else(|e| {
            eprintln!("--plugin-dev {dir}: {e}");
            std::process::exit(2);
        });
        if let Err(e) = core::plugins::Plugin::load(&dir) {
            // stays open: the plugin comes in once the manifest is fixed
            eprintln!("plugin-dev {}: {e}", dir.display());
        }
        dev_dirs.push(dir);
    }
    let dev = !dev_dirs.is_empty();
    if dev {
        core::plugins::set_dev(dev_dirs);
    }
    let Cli { hidden, toggle, tab, .. } = cli;

    // is there an instance already? it gets the request and this one exits, with no window or tray
    let socket = instance::socket_path();
    let mut claim_error = None;
    let server = match instance::claim(&socket, instance::message(tab.as_deref(), hidden, toggle).as_deref()) {
        Ok(instance::Role::Second) if dev => {
            eprintln!(
                "{}",
                tr!("--plugin-dev: close the MiniUtils that is already open (the plugin under development runs in an instance of its own)")
            );
            std::process::exit(1);
        }
        Ok(instance::Role::Second) => return Ok(()),
        Ok(instance::Role::First(server)) => Some(server),
        Err(e) => {
            claim_error = Some(e);
            None
        }
    };
    // only the instance that stays open logs (the second one exits right above)
    let log_file = core::logging::init(dev);
    log::info!(
        "MiniUtils {} starting; log at {}",
        core::about::version_line(),
        log_file.as_deref().map_or("(no file)".into(), |p| p.display().to_string())
    );
    if let Some(e) = claim_error {
        log::warn!("no single instance ({e})");
    }
    autostart::refresh();

    let result = (|| -> anyhow::Result<()> {
        let config = core::config::Config::load();
        let positionable = popup::select_backend(popup::Renderer::from_setting(&config.renderer))?;
        let hub = hub::Hub::new(config, hidden, tab, positionable)?;
        if let Some(server) = &server {
            hub.serve_commands(server);
        }
        hub.quit_on_signal();
        slint::run_event_loop_until_quit()?;
        Ok(())
    })();
    // the config is saved on a thread: finish whatever is pending before exiting
    core::config::flush_saves();
    match &result {
        Ok(()) => log::info!("exited"),
        Err(e) => log::error!("exited with an error: {e:#}"),
    }
    result
}

/// Text output on Windows for an app without a console.
#[cfg(windows)]
mod console {
    use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE};
    use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle};
    use windows::core::w;

    /// A windowed app (`windows_subsystem = "windows"`) starts without a console: `--help`,
    /// and the store would show nothing. Here it attaches to the console of its
    /// caller (if it was a terminal). Redirected output (`> file`, pipe) already works and
    /// is left alone.
    pub fn attach() {
        // SAFETY: plain console calls, at the start of `main`, before anything is written.
        unsafe {
            if AttachConsole(ATTACH_PARENT_PROCESS).is_err() {
                return; // opened from the menu or Explorer: there is no terminal
            }
            for which in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
                if !usable(which) {
                    let console = CreateFileW(
                        w!("CONOUT$"),
                        (GENERIC_READ | GENERIC_WRITE).0,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        None,
                        OPEN_EXISTING,
                        FILE_ATTRIBUTE_NORMAL,
                        None,
                    );
                    if let Ok(console) = console {
                        let _ = SetStdHandle(which, console);
                    }
                }
            }
        }
    }

    /// Does the output already point somewhere (file, pipe or console)?
    unsafe fn usable(which: STD_HANDLE) -> bool {
        // SAFETY: only queries the handle; does not use it.
        unsafe { GetStdHandle(which) }.is_ok_and(|h: HANDLE| !h.is_invalid() && !h.0.is_null())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `--help` and the README's option list have drifted apart before: every option in
    /// `--help` must appear in the README.
    #[test]
    fn readme_mentions_every_option() {
        let readme = include_str!("../README.md");
        let text = help();
        let flags: Vec<&str> = text
            .split(|c: char| c.is_whitespace() || c == '[' || c == ']')
            .filter(|w| w.starts_with("--"))
            .collect();
        assert!(flags.len() >= 5, "no options found in the help: {flags:?}");
        let missing: Vec<&&str> = flags.iter().filter(|f| !readme.contains(**f)).collect();
        assert!(missing.is_empty(), "--help options missing from the README: {missing:?}");
    }

    fn args(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn parse_args_reads_the_options() {
        assert_eq!(parse_args(&[]), Ok(Cli::default()));
        let cli = parse_args(&args("--hidden --tab apps --plugin-dev a --plugin-dev b")).unwrap();
        assert_eq!(
            cli,
            Cli { hidden: true, toggle: false, tab: Some("apps".into()), dev_dirs: vec!["a".into(), "b".into()], command: None }
        );
        assert!(parse_args(&args("--toggle --tab apps")).unwrap().toggle);
        // a page name with spaces comes as one argument
        let cli = parse_args(&["--tab".to_string(), "My page".to_string()]).unwrap();
        assert_eq!(cli.tab.as_deref(), Some("My page"));
        assert_eq!(parse_args(&args("--quit")).unwrap().command, Some(OneShot::Quit));
        assert_eq!(parse_args(&args("--hidden --dirs")).unwrap().command, Some(OneShot::Dirs));
        assert_eq!(parse_args(&args("--check-mascot m.toml")).unwrap().command, Some(OneShot::CheckMascot("m.toml".into())));
        // --help and --version win, wherever they are
        assert_eq!(parse_args(&args("--hiden --help")).unwrap().command, Some(OneShot::Help));
        assert_eq!(parse_args(&args("--tab x -V")).unwrap().command, Some(OneShot::Version));
    }

    #[test]
    fn parse_args_rejects_missing_values_and_unknown_options() {
        // --tab does not take the next option as its value
        assert!(parse_args(&args("--tab --hidden")).is_err());
        assert!(parse_args(&args("--tab")).is_err());
        assert!(parse_args(&args("--plugin-dev a --plugin-dev")).is_err());
        assert!(parse_args(&args("--import-mascot")).is_err());
        let err = parse_args(&args("--hiden")).unwrap_err();
        assert!(err.contains("--hiden"), "{err}");
        assert!(parse_args(&args("--tabs apps")).is_err());
        assert!(parse_args(&args("stray")).is_err());
        assert!(parse_args(&args("--dirs --quit")).is_err());
    }
}
