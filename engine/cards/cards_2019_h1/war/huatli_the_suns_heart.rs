// Generated from the card store by `just card header`: notes go below the end marker.
//! Huatli, the Sun's Heart {2}{G/W}
//! Legendary Planeswalker — Huatli, loyalty 7
//!
//! Each creature you control assigns combat damage equal to its toughness rather than its power.
//! −3: You gain life equal to the greatest toughness among creatures you control.
// End of the generated card header.
// Provisional (unread 59b4cde28c1e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuatliTheSunsHeart
    .abilities(&[
        Ability::rule_change(&assigns_combat_damage(
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            },
            Assigns::Toughness,
        )),
        Ability::activated(Cost::loyalty(-3)).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Greatest(
                Stat::Toughness,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ),
        }),
    ])
    .card();
