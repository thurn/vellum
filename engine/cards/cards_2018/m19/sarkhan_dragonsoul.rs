// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan, Dragonsoul {4}{R}{R}
//! Legendary Planeswalker — Sarkhan, loyalty 5
//!
//! +2: Sarkhan deals 1 damage to each opponent and each creature your opponents control.
//! −3: Sarkhan deals 4 damage to target player or planeswalker.
//! −9: Search your library for any number of Dragon creature cards, put them onto the battlefield,
//! then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarkhanDragonsoul
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_opponent(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ),
            amount: Amount::Fixed(1),
        }),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(4)),
        Ability::activated(Cost::loyalty(-9)).effect(&Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Dragon),
            ]),
            count: Amount::Fixed(u8::MAX),
            found: Found::OntoBattlefield,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
