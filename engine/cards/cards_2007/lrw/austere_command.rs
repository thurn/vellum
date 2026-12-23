// Generated from the card store by `just card header`: notes go below the end marker.
//! Austere Command {4}{W}{W}
//! Sorcery
//!
//! Choose two —
//! • Destroy all artifacts.
//! • Destroy all enchantments.
//! • Destroy all creatures with mana value 3 or less.
//! • Destroy all creatures with mana value 4 or greater.
// End of the generated card header.
// Phase draft 09310a2e73a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AustereCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(&destroy(permanents(Filter::Types(Types::ARTIFACT))), &[]),
            Mode::new(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))), &[]),
            Mode::new(
                &destroy(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    mana_value_at_most(3),
                ]))),
                &[],
            ),
            Mode::new(
                &destroy(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    mana_value_at_least(4),
                ]))),
                &[],
            ),
        ],
    ))])
    .card();
