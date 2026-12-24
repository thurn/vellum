// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan's Rage {4}{R}
//! Instant
//!
//! Sarkhan's Rage deals 5 damage to any target. If you control no Dragons, Sarkhan's Rage deals 2
//! damage to you.
// End of the generated card header.
// Provisional (unread f1740bce3503, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarkhansRage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(5),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Dragon),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                &deal_damage_to(you(), 2),
            ),
        ]))])
    .card();
