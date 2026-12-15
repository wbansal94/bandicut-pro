//! Windows registry read helpers for Bandicut Pro.

pub const APP_KEY: &str = "Software\\Bandicut\\Bandicut Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bandicut Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bandicut Pro") },
        RegValue { name: "Version",     value: String::from("v3.8.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bandicut Pro") },
        RegValue { name: "Publisher",       value: String::from("Bandicut") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bandicut Pro\\uninstall.exe\"") },
    ]
}
