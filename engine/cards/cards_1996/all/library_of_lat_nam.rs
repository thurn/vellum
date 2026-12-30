// Generated from the card store by `just card header`: notes go below the end marker.
//! Library of Lat-Nam {4}{U}
//! Sorcery
//!
//! An opponent chooses one —
//! • You draw three cards at the beginning of the next turn's upkeep.
//! • You search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LibraryOfLatNam
    .abilities(&[
        Ability::modal(&Modal::choose_one(&[
            Mode::new(&delay(1), &[]),
            Mode::new(&search(you(), Filter::Any, Found::ToHand), &[]),
        ]))
        .opponent_chooses_mode(),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 3)),
    ])
    .card();
