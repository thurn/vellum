// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Oil {1}{R}
//! Instant
//!
//! Burning Oil deals 3 damage to target attacking or blocking creature.
//! Flashback {3}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 166bb6dc25bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningOil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{W}"),
        parts: &[],
    }])
    .card();
