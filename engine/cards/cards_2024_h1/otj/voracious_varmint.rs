// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Varmint {1}{G}
//! Creature — Varmint, 2/2
//!
//! Vigilance
//! {1}, Sacrifice this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 2cb5f6897c22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousVarmint
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
