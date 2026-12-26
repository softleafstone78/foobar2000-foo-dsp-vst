//! Minimal command-line interface for the Foobar2000 Foo Dsp Vst helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Foobar2000 Foo Dsp Vst v1.9.26 - Windows helper\n\
     \n\
     USAGE:\n\
         foobar2000-foo-dsp-vst-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Foobar2000 Foo Dsp Vst\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Foobar2000 Foo Dsp Vst and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
