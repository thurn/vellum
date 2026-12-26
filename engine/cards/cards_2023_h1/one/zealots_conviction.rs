// Generated from the card store by `just card header`: notes go below the end marker.
//! Zealot's Conviction {W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! Corrupted — As long as an opponent has three or more poison counters, enchanted creature gets an
//! additional +1/+0 and has first strike.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::ZealotsConviction
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(CORRUPTED),
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        })
        .corrupted(),
    ])
    .card();
