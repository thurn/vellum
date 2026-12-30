// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Gibbons {G}
//! Enchantment
//!
//! When an opponent casts an instant spell, if this permanent is an enchantment, it becomes a 4/4
//! Ape creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenGibbons
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::INSTANT),
    ))
    .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::SetTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Ape),
        ],
        Duration::Indefinite,
    ))])
    .card();
