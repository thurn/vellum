// Generated from the card store by `just card header`: notes go below the end marker.
//! Opal Guardian {W}{W}{W}
//! Enchantment
//!
//! When an opponent casts a creature spell, if this permanent is an enchantment, this enchantment
//! becomes a 3/4 Gargoyle creature with flying and protection from red.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalGuardian
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ))
    .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::AddProtection(Protection::Colors(Colors::RED)),
            Modification::SetTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Gargoyle),
        ],
        Duration::Indefinite,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
