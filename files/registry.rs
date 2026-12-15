//! Windows registry read helpers for Serato Studio 2.

pub const APP_KEY: &str = "Software\\Serato\\Serato Studio 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Serato Studio 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Serato Studio 2") },
        RegValue { name: "Version",     value: String::from("v4.9.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Serato Studio 2") },
        RegValue { name: "Publisher",       value: String::from("Serato") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Serato Studio 2\\uninstall.exe\"") },
    ]
}
