// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Ancients {1}{G}
//! Enchantment
//!
//! When an opponent casts an enchantment spell, if this permanent is an enchantment, it becomes a
//! 5/5 Treefolk creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenAncients
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::SetTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Treefolk),
        ],
        Duration::Indefinite,
    ))])
    .card();
