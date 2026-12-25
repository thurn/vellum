// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Thallid {3}{G}{G}{G}
//! Creature — Fungus, 6/3
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: Regenerate this creature.
// End of the generated card header.
// Provisional (unread e415352a5841, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::FeralThallid
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .effect(&regenerate(this())),
        ])
        .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
        .card();
