// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaman of the Great Hunt {3}{R}
//! Creature — Orc Shaman, 4/2
//!
//! Haste
//! Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on it.
//! Ferocious — {2}{G/U}{G/U}: Draw a card for each creature you control with power 4 or greater.
// End of the generated card header.
// Provisional (unread 7b20433e467d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ShamanOfTheGreatHunt
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&add_counters(that_card(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{G/U}{G/U}{2}"))).effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                power_at_least(4),
            ]))),
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Ferocious")])
    .card();
