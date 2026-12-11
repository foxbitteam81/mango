//! Windows registry read helpers for Mango.

pub const APP_KEY: &str = "Software\\Mango\\Mango";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mango";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mango") },
        RegValue { name: "Version",     value: String::from("v1.3.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mango") },
        RegValue { name: "Publisher",       value: String::from("Mango") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mango\\uninstall.exe\"") },
    ]
}
