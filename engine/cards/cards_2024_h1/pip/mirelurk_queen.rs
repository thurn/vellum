// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirelurk Queen {4}{U}
//! Creature — Crab Mutant, 4/4
//!
//! Vigilance
//! When this creature enters, target player gets two rad counters.
//! Whenever one or more nonland cards are milled, draw a card, then put a +1/+1 counter on this
//! creature. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirelurkQueen
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&add_player_counters(target_player(), CounterKind::Rad, 2)),
        Ability::triggered(&const { Trigger::mills(Players::EachPlayer, nonland(), true) })
            .triggers_once_each_turn()
            .effect(&sequence(&[
                draw(you(), 1),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
