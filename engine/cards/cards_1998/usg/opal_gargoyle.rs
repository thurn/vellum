// Generated from the card store by `just card header`: notes go below the end marker.
//! Opal Gargoyle {1}{W}
//! Enchantment
//!
//! When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 2/2
//! Gargoyle creature with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalGargoyle
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ))
    .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::SetTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Gargoyle),
        ],
        Duration::Indefinite,
    ))])
    .card();
