// Generated from the card store by `just card header`: notes go below the end marker.
//! Sadistic Shell Game {4}{B}
//! Sorcery
//!
//! Starting with the next opponent in turn order, each player chooses a creature you don't control.
//! Destroy the chosen creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SadisticShellGame
    .abilities(&[Ability::spell().effect(&sequence(&[
        collect_each(
            each_opponent(),
            &permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Whose(&Players::You)),
            ])),
            Prompt::new(Purpose::Choose).places(Place::Graveyard, Place::None),
        ),
        destroy(those()),
    ]))])
    .card();
