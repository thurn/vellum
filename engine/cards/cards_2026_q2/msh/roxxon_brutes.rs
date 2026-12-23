// Generated from the card store by `just card header`: notes go below the end marker.
//! Roxxon Brutes {4}{B}
//! Creature — Human Berserker Villain, 4/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever you draw your second card each turn, put a +1/+1 counter on target creature.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft 146431932e72: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoxxonBrutes
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
