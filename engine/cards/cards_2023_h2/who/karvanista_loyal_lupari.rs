// Generated from the card store by `just card header`: notes go below the end marker.
//! Karvanista, Loyal Lupari {4}{G}
//! Legendary Creature — Alien Dog Soldier, 5/5
//!
//! Vigilance, trample, haste
//! Whenever Karvanista attacks, put a +1/+1 counter on each Human you control.
//!
//! Lupari Shield {1}{G}
//! Sorcery — Adventure
//!
//! Humans you control gain indestructible until your next turn. (Then exile this card. You may cast
//! the creature later from exile.)
// End of the generated card header.
// Phase draft 2e3ef595b18e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KarvanistaLoyalLupari,
    PrintedShape::KarvanistaLoyalLupari,
    &[
        Printed::KarvanistaLoyalLupari
            .keywords(
                Keywords::HASTE
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::VIGILANCE),
            )
            .abilities(&[whenever_attacks(&add_counters(
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ))]),
        Printed::LupariShield.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Human),
            ])),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::UntilYourNextTurn,
        ))]),
    ],
);
