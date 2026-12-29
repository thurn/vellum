//! `record`: builds the recordings pack for the present sources if it is missing, and prints
//! its path. It is the one program of the client that plays the engine, kept apart from `client` so
//! that `client` links neither the engine nor the cards (docs/vellum-3d.md, "Edit-to-output time").
//! `just client` runs it when `client` exits with [`vellum_inspect::recordings::MISSING`], and before
//! the tests and the gate.

mod recorder;

use std::process::ExitCode;

use vellum_inspect::full_pack::{GROUPS, MANIFEST, RECORDINGS};

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    if arguments == ["--help"] || arguments == ["-h"] {
        println!(
            "just client record [--all | --manifest [--verify [--stop-on-missing] | --interface] | --groups <group>... | --recordings <name>... \
             | --prefix <recording> | --cards <card>... | --names <prefix>...]"
        );
        println!("With no arguments, record the checked-in corpus and every fixture.");
        println!("--manifest prints each full-pack recording's name, seat and player count.");
        println!("--manifest --verify discovers the current card moments before listing them.");
        println!("--stop-on-missing ends that at the first sign of a missing corpus line.");
        println!("--interface verifies generated moments and keeps declared required names.");
        println!("--groups records the part of that whose names start with a group.");
        println!("--recordings records only the exact recordings named.");
        return ExitCode::SUCCESS;
    }
    let root = vellum_inspect::recordings::root();
    let mode = match arguments
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [MANIFEST] => Some(recorder::Manifest::Declared),
        [MANIFEST, "--verify"] => Some(recorder::Manifest::Verified {
            stop_on_missing: false,
        }),
        [MANIFEST, "--verify", "--stop-on-missing"] => Some(recorder::Manifest::Verified {
            stop_on_missing: true,
        }),
        [MANIFEST, "--interface"] => Some(recorder::Manifest::Interface),
        _ => None,
    };
    if let Some(mode) = mode {
        return match recorder::manifest(&root, mode) {
            Ok(text) => {
                print!("{text}");
                ExitCode::SUCCESS
            }
            Err(why) => {
                eprintln!("record: {why}");
                ExitCode::FAILURE
            }
        };
    }
    if let Err(why) = vellum_inspect::data::checkout() {
        eprintln!("record: {why}");
        return ExitCode::FAILURE;
    }
    // The full pack holds every group and corpus/fixture recording, so one already built serves.
    if arguments
        .first()
        .is_some_and(|first| first == GROUPS || first == RECORDINGS)
    {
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
