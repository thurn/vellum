// Generated from the card store by `just card header`: notes go below the end marker.
//! Resplendent Mentor {4}{W}
//! Creature — Kithkin Cleric, 2/2
//!
//! White creatures you control have "{T}: You gain 1 life."
// End of the generated card header.
// Phase draft 1af1cbf7ee05: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
