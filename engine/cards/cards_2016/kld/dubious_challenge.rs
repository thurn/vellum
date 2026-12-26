// Generated from the card store by `just card header`: notes go below the end marker.
//! Dubious Challenge {3}{G}
//! Sorcery
//!
//! Look at the top ten cards of your library, exile up to two creature cards from among them, then
//! shuffle. Target opponent may choose one of the exiled cards and put it onto the battlefield
//! under their control. Put the rest onto the battlefield under your control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DubiousChallenge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&dig_looking(
            you(),
            Amount::Fixed(10),
            Taken::ExileThenShare {
                filter: &creature(),
                max: 2,
                chooser: &target_player(),
            },
            LibraryRest::Shuffled,
        ))])
    .card();
