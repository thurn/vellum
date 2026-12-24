// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent Assassin {3}{B}{B}
//! Creature — Snake Assassin, 2/2
//!
//! When this creature enters, you may destroy target nonblack creature.
// End of the generated card header.
// Provisional (unread 050501519448, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentAssassin
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
