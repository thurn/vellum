// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Exhale {1}{R}
//! Sorcery
//!
//! You may cast this spell as though it had flash if you behold a Dragon as an additional cost to
//! cast it. (To behold a Dragon, choose a Dragon you control or reveal a Dragon card from your
//! hand.)
//! Molten Exhale deals 4 damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenExhale
    .casting(&[CastingOption::AdditionalForFlash {
        cost: ManaCost::NONE,
        parts: &[CostPart::behold(&Filter::Subtype(Subtype::Dragon))],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();
