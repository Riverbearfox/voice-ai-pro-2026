//! Windows registry read helpers for Voice Ai Pro 2026.

pub const APP_KEY: &str = "Software\\Voice\\Voice Ai Pro 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Voice Ai Pro 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Voice Ai Pro 2026") },
        RegValue { name: "Version",     value: String::from("v2.5.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Voice Ai Pro 2026") },
        RegValue { name: "Publisher",       value: String::from("Voice") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Voice Ai Pro 2026\\uninstall.exe\"") },
    ]
}
