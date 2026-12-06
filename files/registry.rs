//! Windows registry read helpers for Sourcetree.

pub const APP_KEY: &str = "Software\\Sourcetree\\Sourcetree";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sourcetree";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sourcetree") },
        RegValue { name: "Version",     value: String::from("v2.5.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sourcetree") },
        RegValue { name: "Publisher",       value: String::from("Sourcetree") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sourcetree\\uninstall.exe\"") },
    ]
}
