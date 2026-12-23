// Generated from the card store by `just card header`: notes go below the end marker.
//! The Clone Saga {3}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Surveil 3.
//! II — When you next cast a creature spell this turn, copy it, except the copy isn't legendary.
//! III — Choose a card name. Whenever a creature with the chosen name deals combat damage to a
//! player this turn, draw a card.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::TheCloneSaga
    .abilities(&[
        Ability::chapter(1).effect(&surveil(you(), 3)),
        Ability::chapter(2).effect(&delay(3)),
        Ability::chapter(3).effect(&sequence(&[
            choose_value(you(), ChosenKind::CardName),
            grant_trigger(4),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, creature()).next_this_turn()).effect(
            &copy_spell_except_keeping_targets(Objects::TriggeredOn, ExceptIx::new(0)),
        ),
        Ability::triggered(
            &Trigger::deals_damage(Subject::A(creature()), Dealing::Combat, DealtTo::Player)
                .until(Duration::EndOfTurn)
                .with_the_chosen_name(),
        )
        .effect(&draw(you(), 1)),
    ])
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card();
