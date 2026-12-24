// Generated from the card store by `just card header`: notes go below the end marker.
//! Resplendent Mentor {4}{W}
//! Creature — Kithkin Cleric, 2/2
//!
//! White creatures you control have "{T}: You gain 1 life."
// End of the generated card header.
// Provisional (unread 1af1cbf7ee05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResplendentMentor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::WHITE),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))])
    .card();
