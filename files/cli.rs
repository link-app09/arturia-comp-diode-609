//! Minimal command-line interface for the Arturia Comp Diode 609 helper binary.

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
    "Arturia Comp Diode 609 v3.7.13 - Windows helper\n\
     \n\
     USAGE:\n\
         arturia-comp-diode-609-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Arturia Comp Diode 609\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Arturia Comp Diode 609 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
