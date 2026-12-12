//! Windows registry read helpers for Notch.

pub const APP_KEY: &str = "Software\\Notch\\Notch";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Notch";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Notch") },
        RegValue { name: "Version",     value: String::from("v2.5.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Notch") },
        RegValue { name: "Publisher",       value: String::from("Notch") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Notch\\uninstall.exe\"") },
    ]
}
