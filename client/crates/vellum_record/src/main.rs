//! `record`: builds the recordings pack for the present sources if it is missing, and prints
//! its path. It is the one program of the client that plays the engine, kept apart from `client` so
//! that `client` links neither the engine nor the cards (docs/vellum-3d.md, "Edit-to-output time").
//! `just client` runs it when `client` exits with [`vellum_inspect::recordings::MISSING`], and before
//! the tests and the gate.

mod recorder;

use std::process::ExitCode;

use vellum_inspect::full_pack::GROUPS;

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    if arguments == ["--help"] || arguments == ["-h"] {
        println!(
            "just client record [--all | --groups <group>... | --prefix <recording> | --cards <card>... \
             | --names <prefix>...]"
        );
        println!("With no arguments, record the checked-in corpus and every fixture.");
        println!("--groups records the part of that whose names start with a group.");
        return ExitCode::SUCCESS;
    }
    if let Err(why) = vellum_inspect::data::checkout() {
        eprintln!("record: {why}");
        return ExitCode::FAILURE;
    }
    let root = vellum_inspect::recordings::root();
    // The full pack holds every group, so one that is built already serves.
    if arguments.first().is_some_and(|first| first == GROUPS) {
        match vellum_inspect::full_pack::present() {
            Ok(Some(path)) => {
                println!("{}", path.display());
                return ExitCode::SUCCESS;
            }
            Ok(None) => {}
            Err(why) => {
                eprintln!("record: {why}");
                return ExitCode::FAILURE;
            }
        }
    }
    let selection = match recorder::Selection::parse(&root, &arguments) {
        Ok(selection) => selection,
        Err(why) => {
            eprintln!("record: {why}");
            return ExitCode::FAILURE;
        }
    };
    match vellum_inspect::recordings::build(
        &arguments,
        &recorder::Cli {
            root,
            selection,
            extra: std::sync::OnceLock::new(),
        },
    ) {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("record: {why}");
            ExitCode::FAILURE
        }
    }
}
