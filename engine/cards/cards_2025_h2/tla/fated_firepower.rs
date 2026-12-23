// Generated from the card store by `just card header`: notes go below the end marker.
//! Fated Firepower {X}{R}{R}{R}
//! Enchantment
//!
//! Flash
//! This enchantment enters with X fire counters on it.
//! If a source you control would deal damage to an opponent or a permanent an opponent controls, it
//! deals that much damage plus an amount of damage equal to the number of fire counters on this
//! enchantment instead.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatedFirepower
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Fire,
            &Amount::X,
        )),
        Ability::replacing(&Replacement {
            replaces: vellum_card::Replaced::Damage(&DamageMatch {
                source: yours(),
                to: Some(Recipients::Both(
                    Players::EachOpponent,
                    permanents(Filter::Whose(&Players::EachOpponent)),
                )),
                combat: None,
            }),
            rewrite: Rewrite::PlusAmount(&Amount::Counters(this(), CounterKind::Fire)),
        }),
    ])
    .card();
