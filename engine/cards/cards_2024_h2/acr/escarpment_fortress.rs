// Generated from the card store by `just card header`: notes go below the end marker.
//! Escarpment Fortress {4}{W}
//! Creature — Wall, 3/5
//!
//! Defender (This creature can't attack.)
//! Reach (This creature can block creatures with flying.)
//! Other creatures you control get +1/+0.
//! Whenever you attack with two or more creatures, draw a card.
// End of the generated card header.
// Phase draft b6f1c63c0db1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscarpmentFortress
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::at_least(2),
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
