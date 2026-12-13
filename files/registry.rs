//! Windows registry read helpers for Rigol Ultra Sigma.

pub const APP_KEY: &str = "Software\\Rigol\\Rigol Ultra Sigma";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rigol Ultra Sigma";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rigol Ultra Sigma") },
        RegValue { name: "Version",     value: String::from("v3.3.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rigol Ultra Sigma") },
        RegValue { name: "Publisher",       value: String::from("Rigol") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rigol Ultra Sigma\\uninstall.exe\"") },
    ]
}
