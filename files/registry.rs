//! Windows registry read helpers for Realflow.

pub const APP_KEY: &str = "Software\\Realflow\\Realflow";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Realflow";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Realflow") },
        RegValue { name: "Version",     value: String::from("v1.1.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Realflow") },
        RegValue { name: "Publisher",       value: String::from("Realflow") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Realflow\\uninstall.exe\"") },
    ]
}
