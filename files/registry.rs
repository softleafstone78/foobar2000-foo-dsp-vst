//! Windows registry read helpers for Foobar2000 Foo Dsp Vst.

pub const APP_KEY: &str = "Software\\Foobar2000\\Foobar2000 Foo Dsp Vst";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Foobar2000 Foo Dsp Vst";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Foobar2000 Foo Dsp Vst") },
        RegValue { name: "Version",     value: String::from("v1.9.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Foobar2000 Foo Dsp Vst") },
        RegValue { name: "Publisher",       value: String::from("Foobar2000") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Foobar2000 Foo Dsp Vst\\uninstall.exe\"") },
    ]
}
