// Generated from the card store by `just card header`: notes go below the end marker.
//! Morality Shift {5}{B}{B}
//! Sorcery
//!
//! Exchange your graveyard and library. Then shuffle your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoralityShift
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ExchangeZones(vellum_card::ExchangeZones {
            player: you(),
            first: Zone::Graveyard,
            second: Zone::Library,
        }),
        shuffle(you()),
    ]))])
    .card();
