//! Windows registry read helpers for Winzip 29 Pro.

pub const APP_KEY: &str = "Software\\Winzip\\Winzip 29 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Winzip 29 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Winzip 29 Pro") },
        RegValue { name: "Version",     value: String::from("v1.1.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Winzip 29 Pro") },
        RegValue { name: "Publisher",       value: String::from("Winzip") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Winzip 29 Pro\\uninstall.exe\"") },
    ]
}
