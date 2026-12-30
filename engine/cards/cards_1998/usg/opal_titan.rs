// Generated from the card store by `just card header`: notes go below the end marker.
//! Opal Titan {2}{W}{W}
//! Enchantment
//!
//! When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 4/4
//! Giant creature with protection from each of that spell's colors.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalTitan
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ))
    .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddProtection(Protection::ColorsOf(&Objects::TriggeredOn)),
            Modification::SetTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Giant),
        ],
        Duration::Indefinite,
    ))])
    .card();
