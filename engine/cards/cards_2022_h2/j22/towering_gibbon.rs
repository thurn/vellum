// Generated from the card store by `just card header`: notes go below the end marker.
//! Towering Gibbon {3}{G}
//! Creature — Ape, */4
//!
//! Reach
//! Towering Gibbon's power is equal to the greatest mana value among creatures you control.
// End of the generated card header.
// Provisional (unread b389d73bb768, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToweringGibbon
    .keywords(Keywords::REACH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Greatest(
            Stat::ManaValue,
            &permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ))],
    })])
    .card();
