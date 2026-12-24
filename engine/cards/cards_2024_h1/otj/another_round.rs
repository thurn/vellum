// Generated from the card store by `just card header`: notes go below the end marker.
//! Another Round {X}{X}{2}{W}
//! Sorcery
//!
//! Exile any number of creatures you control, then return them to the battlefield under their
//! owner's control. Then repeat this process X more times.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Exile any number of creatures you control, then return them to the battlefield under their
/// owner's control."
static ROUND: Effect = sequence(&[
    choose_any_number(
        you(),
        permanents(Filter::All(&[creature(), yours()])),
        Prompt::new(Purpose::Choose),
    ),
    exile(those()),
    return_to_battlefield(those()),
]);

pub static CARD: CardDef = Printed::AnotherRound
    .abilities(&[Ability::spell().effect(&do_times(&Amount::Plus(1, &Amount::X), &ROUND))])
    .card();
