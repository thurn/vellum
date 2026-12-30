// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderclap {2}{R}
//! Instant
//!
//! You may sacrifice a Mountain rather than pay this spell's mana cost.
//! Thunderclap deals 3 damage to target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thunderclap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::Subtype(Subtype::Mountain))],
    }])
    .card();
