// Generated from the card store by `just card header`: notes go below the end marker.
//! Azra Oddsmaker {1}{B}{R}
//! Creature — Azra Warrior, 3/3
//!
//! At the beginning of combat on your turn, you may discard a card. If you do, choose a creature.
//! Whenever that creature deals combat damage to a player this turn, you draw two cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::AzraOddsmaker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        choose(
                            you(),
                            permanents(creature()),
                            Prompt::new(Purpose::Choose).most(1),
                        ),
                        delay_with(1, those()),
                    ]),
                ),
            ]),
        ),
        // "That creature" is the one chosen.
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Combat,
                    DealtTo::Player,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&draw(you(), 2)),
    ])
    .card();
