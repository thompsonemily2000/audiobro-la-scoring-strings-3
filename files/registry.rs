//! Windows registry read helpers for Audiobro La Scoring Strings 3.

pub const APP_KEY: &str = "Software\\Audiobro\\Audiobro La Scoring Strings 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audiobro La Scoring Strings 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audiobro La Scoring Strings 3") },
        RegValue { name: "Version",     value: String::from("v3.1.4") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audiobro La Scoring Strings 3") },
        RegValue { name: "Publisher",       value: String::from("Audiobro") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audiobro La Scoring Strings 3\\uninstall.exe\"") },
    ]
}
