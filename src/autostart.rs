//! The per-user "start at login" entry in the Windows registry. Needs no admin rights.

use std::{env, io};

use windows_registry::CURRENT_USER;

/// Passed at login so Scratchy starts in the tray without showing its window.
pub const HIDDEN_ARG: &str = "--hidden";

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "Scratchy";

/// Whether login starts this exact exe. An entry for another copy counts as off.
pub fn is_enabled() -> bool {
    let Ok(command) = command() else { return false };
    CURRENT_USER
        .open(RUN_KEY)
        .and_then(|key| key.get_string(VALUE_NAME))
        .is_ok_and(|current| current == command)
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    let key = CURRENT_USER.create(RUN_KEY)?;
    if enabled {
        key.set_string(VALUE_NAME, command()?)?;
    } else {
        key.remove_value(VALUE_NAME)?;
    }
    Ok(())
}

fn command() -> io::Result<String> {
    // Quoted, because the path may contain spaces.
    Ok(format!(
        "\"{}\" {HIDDEN_ARG}",
        env::current_exe()?.display()
    ))
}
