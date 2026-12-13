//! Windows registry read helpers for Thermo Proteome Discoverer.

pub const APP_KEY: &str = "Software\\Thermo\\Thermo Proteome Discoverer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Thermo Proteome Discoverer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Thermo Proteome Discoverer") },
        RegValue { name: "Version",     value: String::from("v2.4.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Thermo Proteome Discoverer") },
        RegValue { name: "Publisher",       value: String::from("Thermo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Thermo Proteome Discoverer\\uninstall.exe\"") },
    ]
}
