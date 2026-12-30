// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Guerrillas {G}
//! Enchantment
//!
//! When an opponent casts an artifact spell, if this permanent is an enchantment, it becomes a 5/3
//! Soldier creature with trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenGuerrillas
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::ARTIFACT),
    ))
    .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::SetTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Soldier),
        ],
        Duration::Indefinite,
    ))])
    .card();
