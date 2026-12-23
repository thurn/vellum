// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallia, the Merrymaker {1}{R}
//! Legendary Creature — Satyr, 2/1
//!
//! Haste
//! Each other creature you control with a +1/+1 counter on it has haste.
//! {1}{R}, {T}: Put a +1/+1 counter on target creature that entered this turn.
// End of the generated card header.
// Phase draft ca3c946e328b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalliaTheMerrymaker
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnteredThisTurn]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
