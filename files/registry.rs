//! Windows registry read helpers for Amd Adrenalin 24 12.

pub const APP_KEY: &str = "Software\\Amd\\Amd Adrenalin 24 12";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Amd Adrenalin 24 12";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Amd Adrenalin 24 12") },
        RegValue { name: "Version",     value: String::from("v1.3.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Amd Adrenalin 24 12") },
        RegValue { name: "Publisher",       value: String::from("Amd") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Amd Adrenalin 24 12\\uninstall.exe\"") },
    ]
}
