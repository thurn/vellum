// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Betrayers {1}{G}{G}
//! Creature — Phyrexian Elf Warrior, 3/1
//!
//! This creature has infect as long as an opponent is poisoned. (It deals damage to creatures in
//! the form of -1/-1 counters and to players in the form of poison counters.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianBetrayers
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::PlayerCounters(Players::You, CounterKind::Poison),
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::INFECT)],
    })])
    .card();
