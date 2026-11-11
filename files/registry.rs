//! Windows registry read helpers for Grass Valley Edius 11 Pro.

pub const APP_KEY: &str = "Software\\Grass\\Grass Valley Edius 11 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Grass Valley Edius 11 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Grass Valley Edius 11 Pro") },
        RegValue { name: "Version",     value: String::from("v2.0.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Grass Valley Edius 11 Pro") },
        RegValue { name: "Publisher",       value: String::from("Grass") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Grass Valley Edius 11 Pro\\uninstall.exe\"") },
    ]
}
