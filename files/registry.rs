//! Windows registry read helpers for Thinkbox Stoke Mx.

pub const APP_KEY: &str = "Software\\Thinkbox\\Thinkbox Stoke Mx";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Thinkbox Stoke Mx";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Thinkbox Stoke Mx") },
        RegValue { name: "Version",     value: String::from("v1.2.3") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Thinkbox Stoke Mx") },
        RegValue { name: "Publisher",       value: String::from("Thinkbox") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Thinkbox Stoke Mx\\uninstall.exe\"") },
    ]
}
