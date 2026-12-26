// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparkhunter Masticore {3}
//! Artifact Creature — Masticore, 3/4
//!
//! As an additional cost to cast this spell, discard a card.
//! Protection from planeswalkers
//! {1}: This creature deals 1 damage to target planeswalker.
//! {3}: This creature gains indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkhunterMasticore
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(&Filter::Types(
                Types::PLANESWALKER,
            )))],
        }),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
