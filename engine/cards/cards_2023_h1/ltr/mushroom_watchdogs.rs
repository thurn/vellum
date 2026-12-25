// Generated from the card store by `just card header`: notes go below the end marker.
//! Mushroom Watchdogs {1}{G}
//! Creature — Dog, 2/2
//!
//! Sacrifice a Food: Put a +1/+1 counter on this creature. It gains vigilance until end of turn.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread d8b3aa107a49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MushroomWatchdogs
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Food,
        ))]))
        .as_a_sorcery()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
