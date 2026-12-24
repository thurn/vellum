// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost in the Maze {X}{U}{U}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, tap X target creatures. Put a stun counter on each of those
//! creatures you don't control. (If a permanent with a stun counter would become untapped, remove
//! one from it instead.)
//! Tapped creatures you control have hexproof.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostInTheMaze
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&sequence(&[
            Effect::Tap(target()),
            Effect::AddCounters {
                objects: Objects::Matching(&target(), Filter::Whose(&Players::EachOpponent)),
                kind: CounterKind::Stun,
                count: Amount::Fixed(1),
            },
        ]))
        .target(&TargetSpec::exactly_x(TargetKind::Permanent, creature())),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Tapped,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .card();
