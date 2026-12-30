// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalemne's Captain {3}{W}{W}
//! Creature — Giant Soldier, 5/5
//!
//! Vigilance
//! {5}{W}{W}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
//! When this creature becomes monstrous, exile all artifacts and enchantments.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KalemnesCaptain
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{W}{W}"))).effect(&monstrosity(3)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS).effect(&exile(permanents(Filter::AnyOf(
            &[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ],
        )))),
    ])
    .card();
