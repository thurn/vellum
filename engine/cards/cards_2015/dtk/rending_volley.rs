// Generated from the card store by `just card header`: notes go below the end marker.
//! Rending Volley {R}
//! Instant
//!
//! This spell can't be countered.
//! Rending Volley deals 4 damage to target white or blue creature.
// End of the generated card header.
// Provisional (unread 89cfb15c6e80, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RendingVolley
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::WHITE),
                    ]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
