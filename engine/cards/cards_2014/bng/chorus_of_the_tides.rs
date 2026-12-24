// Generated from the card store by `just card header`: notes go below the end marker.
//! Chorus of the Tides {3}{U}
//! Creature — Siren, 3/2
//!
//! Flying
//! Heroic — Whenever you cast a spell that targets this creature, scry 1. (To scry 1, look at the
//! top card of your library, then you may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread eb5514abae03, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChorusOfTheTides
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&scry(you(), 1)),
    ])
    .card();
