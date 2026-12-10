// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
#[cfg(target_os = "linux")]
use std::{io, path::Path, process};

fn main() {
    if handle_terminal_request() {
        return;
    }

    #[cfg(target_os = "linux")]
    if let Err(error) = restore_appimage_working_directory() {
        eprintln!("Could not restore the AppImage working directory: {error}");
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
fn restore_appimage_working_directory() -> io::Result<()> {
    if env::var_os("APPIMAGE").is_some() {
        // The AppImage's Bash launcher sets PWD before linuxdeploy changes into AppDir/usr.
        if let Some(directory) = env::var_os("PWD") {
            let directory = Path::new(&directory);
            if directory.is_absolute() {
                env::set_current_dir(directory)?;
            }
        }
    }
    Ok(())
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
    use std::env;
    use std::error::Error;
    use std::path::Path;
    use std::process::Command;

    use super::restore_appimage_working_directory;

    #[test]
    fn appimage_restores_the_invoking_directory_before_startup() -> Result<(), Box<dyn Error>> {
        if env::var_os("LITESTATION_TEST_APPIMAGE_CWD").is_some() {
            restore_appimage_working_directory()?;
            assert_eq!(env::current_dir()?, Path::new("/"));
            return Ok(());
        }

        let status = Command::new(env::current_exe()?)
            .args(["--exact", "tests::appimage_restores_the_invoking_directory_before_startup"])
            .env("LITESTATION_TEST_APPIMAGE_CWD", "1")
            .env("APPIMAGE", "/example/LiteStation.AppImage")
            .env("PWD", "/")
            .current_dir(env::temp_dir())
            .status()?;
        assert!(status.success());
        Ok(())
    }

    #[test]
    fn non_appimage_launch_does_not_use_pwd() -> Result<(), Box<dyn Error>> {
        if env::var_os("LITESTATION_TEST_NORMAL_CWD").is_some() {
            let original = env::current_dir()?;
            restore_appimage_working_directory()?;
            assert_eq!(env::current_dir()?, original);
            return Ok(());
        }

        let status = Command::new(env::current_exe()?)
            .args(["--exact", "tests::non_appimage_launch_does_not_use_pwd"])
            .env("LITESTATION_TEST_NORMAL_CWD", "1")
            .env_remove("APPIMAGE")
            .env("PWD", "/")
            .current_dir(env::temp_dir())
            .status()?;
        assert!(status.success());
        Ok(())
    }
}
