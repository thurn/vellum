// Generated from the card store by `just card header`: notes go below the end marker.
//! Bard, Heir of Girion {2}{W}{U}
//! Legendary Creature — Human Archer, 4/4
//!
//! Reach, vigilance
//! Other creatures you control get +1/+1.
//! Whenever you attack, draw a card.
// End of the generated card header.
// Provisional (unread 1acb7423e36c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BardHeirOfGirion
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&draw(you(), 1)),
    ])
    .card();
