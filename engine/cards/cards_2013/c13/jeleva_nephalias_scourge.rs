// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeleva, Nephalia's Scourge {1}{U}{B}{R}
//! Legendary Creature — Vampire Wizard, 1/3
//!
//! Flying
//! When Jeleva enters, each player exiles the top X cards of their library, where X is the amount
//! of mana spent to cast Jeleva.
//! Whenever Jeleva attacks, you may cast an instant or sorcery spell from among cards exiled with
//! Jeleva without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JelevaNephaliasScourge
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&Effect::ExileLinked(top_of_library_amount(
            &Players::EachPlayer,
            &Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
        ))),
        Ability::triggered(&Trigger::ATTACKS).effect(&may_cast_on(
            you(),
            Objects::ExiledWithThis,
            &CastTerms::FREE.spells(&Filter::Types(Types::INSTANT.union(Types::SORCERY))),
        )),
    ])
    .card();
