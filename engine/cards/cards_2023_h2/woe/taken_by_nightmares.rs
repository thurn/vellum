// Generated from the card store by `just card header`: notes go below the end marker.
//! Taken by Nightmares {2}{B}{B}
//! Instant
//!
//! Exile target creature. If you control an enchantment, scry 2.
// End of the generated card header.
// Phase draft 58610693e748: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakenByNightmares
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &scry(you(), 2),
            ),
        ]))])
    .card();
