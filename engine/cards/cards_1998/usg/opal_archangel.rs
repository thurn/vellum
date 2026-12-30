// Generated from the card store by `just card header`: notes go below the end marker.
//! Opal Archangel {4}{W}
//! Enchantment
//!
//! When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 5/5
//! Angel creature with flying and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalArchangel
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ))
    .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
            Modification::SetTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Angel),
        ],
        Duration::Indefinite,
    ))])
    .card();
