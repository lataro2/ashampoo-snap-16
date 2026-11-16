//! Windows registry read helpers for Ashampoo Snap 16.

pub const APP_KEY: &str = "Software\\Ashampoo\\Ashampoo Snap 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ashampoo Snap 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ashampoo Snap 16") },
        RegValue { name: "Version",     value: String::from("v4.8.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ashampoo Snap 16") },
        RegValue { name: "Publisher",       value: String::from("Ashampoo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ashampoo Snap 16\\uninstall.exe\"") },
    ]
}
