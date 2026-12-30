// Generated from the card store by `just card header`: notes go below the end marker.
//! Opal Champion {2}{W}
//! Enchantment
//!
//! When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 3/3
//! Knight creature with first strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalChampion
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ))
    .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
            Modification::SetTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Knight),
        ],
        Duration::Indefinite,
    ))])
    .card();
