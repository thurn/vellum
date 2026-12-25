// Generated from the card store by `just card header`: notes go below the end marker.
//! Misthios's Fury {1}{R}
//! Instant
//!
//! Misthios's Fury deals 3 damage to target creature. If you control an Equipment, Misthios's Fury
//! also deals 2 damage to that creature's controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_EQUIPMENT: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::MisthiossFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            if_then(
                Condition::Compare(
                    Amount::Count(&YOUR_EQUIPMENT),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &deal_damage_to(controller_of(target()), 2),
            ),
        ]))])
    .card();
