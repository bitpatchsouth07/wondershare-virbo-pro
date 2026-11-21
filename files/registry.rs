//! Windows registry read helpers for Wondershare Virbo Pro.

pub const APP_KEY: &str = "Software\\Wondershare\\Wondershare Virbo Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wondershare Virbo Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wondershare Virbo Pro") },
        RegValue { name: "Version",     value: String::from("v1.8.26") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wondershare Virbo Pro") },
        RegValue { name: "Publisher",       value: String::from("Wondershare") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wondershare Virbo Pro\\uninstall.exe\"") },
    ]
}
