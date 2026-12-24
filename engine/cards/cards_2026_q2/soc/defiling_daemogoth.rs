// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiling Daemogoth {3}{B}{B}
//! Creature — Demon, 5/4
//!
//! Menace
//! Whenever a creature you control deals combat damage to a player, you gain 1 life.
//! At the beginning of your end step, each opponent loses X life, where X is the amount of life you
//! gained this turn.
// End of the generated card header.
// Provisional (unread 92c4850febe6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::DefilingDaemogoth
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&gain_life(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            }),
    ])
    .card();
