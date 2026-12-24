// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Amulet {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice a creature: Draw a card and put a soul counter on this artifact. Activate
//! only as a sorcery.
//! {4}, {T}, Sacrifice this artifact: Each opponent loses life equal to the number of soul counters
//! on this artifact.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousAmulet
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ],
        ))
        .as_a_sorcery()
        .effect(&sequence(&[
            draw(you(), 1),
            add_counters(this(), CounterKind::Soul, 1),
        ])),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Counters(Objects::This, CounterKind::Soul),
            },
        ),
    ])
    .card();
