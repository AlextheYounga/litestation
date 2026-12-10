// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
#[cfg(target_os = "linux")]
use std::{ffi::OsString, io, os::unix::process::CommandExt, path::Path, process};

fn main() {
    if handle_terminal_request() {
        return;
    }

    #[cfg(target_os = "linux")]
    if let Err(error) = resolve_appimage_arguments() {
        eprintln!("Could not resolve AppImage database paths: {error}");
        process::exit(1);
    }

    #[cfg(target_os = "linux")]
    // SAFETY: these variables are set before Tauri or any other application threads start.
    unsafe {
        env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
    }

    litestation_lib::run();
}

#[cfg(target_os = "linux")]
fn resolve_appimage_arguments() -> io::Result<()> {
    if env::var_os("APPIMAGE").is_none() {
        return Ok(());
    }

    // Bash preserves the caller's PWD before linuxdeploy changes into AppDir/usr.
    let Some(directory) = env::var_os("PWD") else {
        return Ok(());
    };
    let directory = Path::new(&directory);
    if !directory.is_absolute() {
        return Ok(());
    }

    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    let resolved = absolute_database_arguments(&arguments, directory);
    if resolved == arguments {
        return Ok(());
    }

    // The single-instance plugin forwards process arguments, so restart with the
    // resolved paths while retaining the working directory required by WebKit.
    Err(process::Command::new(env::current_exe()?).args(resolved).exec())
}

#[cfg(target_os = "linux")]
fn absolute_database_arguments(arguments: &[OsString], directory: &Path) -> Vec<OsString> {
    let mut options_ended = false;
    arguments
        .iter()
        .map(|argument| {
            if !options_ended && argument == "--" {
                options_ended = true;
                return argument.clone();
            }
            if !options_ended && argument.to_string_lossy().starts_with('-') {
                return argument.clone();
            }
            let path = Path::new(argument);
            if path.is_absolute() {
                argument.clone()
            } else {
                directory.join(path).into_os_string()
            }
        })
        .collect()
}

fn handle_terminal_request() -> bool {
    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == "--" {
            return false;
        }
        if argument == "--help" || argument == "-h" {
            println!(
                "LiteStation {version}\n\nOpen one or more SQLite databases in LiteStation\n\nUsage: litestation [DATABASE]...\n\nArguments:\n  [DATABASE]...  SQLite database paths\n\nOptions:\n  -h, --help     Print help\n  -V, --version  Print version",
                version = env!("CARGO_PKG_VERSION")
            );
            return true;
        }
        if argument == "--version" || argument == "-V" {
            println!("LiteStation {}", env!("CARGO_PKG_VERSION"));
            return true;
        }
    }
    false
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::ffi::OsString;
    use std::path::Path;

    use super::absolute_database_arguments;

    #[test]
    fn appimage_resolves_relative_database_arguments_from_the_invoking_directory() {
        let arguments = [".data/database.sqlite", "/other/database.sqlite", "with spaces.db"].map(OsString::from);
        let resolved = absolute_database_arguments(&arguments, Path::new("/home/user/project"));

        assert_eq!(
            resolved,
            ["/home/user/project/.data/database.sqlite", "/other/database.sqlite", "/home/user/project/with spaces.db"]
                .map(OsString::from)
        );
        assert_eq!(absolute_database_arguments(&resolved, Path::new("/home/user/project")), resolved);
    }

    #[test]
    fn appimage_preserves_options_and_resolves_paths_after_option_separator() {
        let arguments = ["--unknown", "--", "-database.sqlite"].map(OsString::from);

        assert_eq!(
            absolute_database_arguments(&arguments, Path::new("/home/user")),
            ["--unknown", "--", "/home/user/-database.sqlite"].map(OsString::from)
        );
    }
}
