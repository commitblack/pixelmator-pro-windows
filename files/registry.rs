//! Windows registry read helpers for Pixelmator Pro Windows.

pub const APP_KEY: &str = "Software\\Pixelmator\\Pixelmator Pro Windows";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pixelmator Pro Windows";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pixelmator Pro Windows") },
        RegValue { name: "Version",     value: String::from("v2.2.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pixelmator Pro Windows") },
        RegValue { name: "Publisher",       value: String::from("Pixelmator") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pixelmator Pro Windows\\uninstall.exe\"") },
    ]
}
