// Generated from the card store by `just card header`: notes go below the end marker.
//! Imposing Sovereign {1}{W}
//! Creature — Human Noble, 2/1
//!
//! Creatures your opponents control enter tapped.
// End of the generated card header.
// Provisional (unread 75b741aa4eee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImposingSovereign
    .abilities(&[Ability::replacing(&Replacement::enter_tapped(
        &Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ))])
    .card();
