// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldier of the Pantheon {W}
//! Creature — Human Soldier, 2/1
//!
//! Protection from multicolored
//! Whenever an opponent casts a multicolored spell, you gain 1 life.
// End of the generated card header.
// Provisional (unread 32da3d17e093, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldierOfThePantheon
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::MULTICOLORED)],
        }),
        Ability::triggered(&const { Trigger::casts(Players::EachOpponent, Filter::Multicolored) })
            .effect(&gain_life(you(), 1)),
    ])
    .card();
