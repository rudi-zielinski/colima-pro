//! Windows registry read helpers for Colima Pro.

pub const APP_KEY: &str = "Software\\Colima\\Colima Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Colima Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Colima Pro") },
        RegValue { name: "Version",     value: String::from("v2.1.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Colima Pro") },
        RegValue { name: "Publisher",       value: String::from("Colima") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Colima Pro\\uninstall.exe\"") },
    ]
}
