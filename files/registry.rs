//! Windows registry read helpers for Arturia Comp Tube Sta.

pub const APP_KEY: &str = "Software\\Arturia\\Arturia Comp Tube Sta";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Arturia Comp Tube Sta";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Arturia Comp Tube Sta") },
        RegValue { name: "Version",     value: String::from("v1.3.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Arturia Comp Tube Sta") },
        RegValue { name: "Publisher",       value: String::from("Arturia") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Arturia Comp Tube Sta\\uninstall.exe\"") },
    ]
}
