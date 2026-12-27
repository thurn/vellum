//! Link the current registry to the scenario commands. Compiling the commands in
//! `vellum_card_checks` keeps them out of the rebuild after each card edit.

fn main() -> std::process::ExitCode {
    vellum_cards::scenario_command()
}
