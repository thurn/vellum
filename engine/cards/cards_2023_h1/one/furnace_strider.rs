// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Strider {4}{R}
//! Creature — Phyrexian Beast, 4/5
//!
//! This creature enters with two oil counters on it.
//! Remove an oil counter from this creature: Target creature you control gains haste until end of
//! turn.
// End of the generated card header.
// Provisional (unread adaa27efd35c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceStrider
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Oil)]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
