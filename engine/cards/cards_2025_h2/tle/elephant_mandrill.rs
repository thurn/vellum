// Generated from the card store by `just card header`: notes go below the end marker.
//! Elephant-Mandrill {2}{G}
//! Creature — Elephant Monkey, 3/2
//!
//! Reach
//! When this creature enters, each player creates a Food token. (It's an artifact with "{2}, {T},
//! Sacrifice this token: You gain 3 life.")
//! At the beginning of combat on your turn, this creature gets +1/+1 until end of turn for each
//! artifact your opponents control.
// End of the generated card header.
// Provisional (unread a99bbea84d58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::ElephantMandrill
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&create_tokens(each_player(), &FOOD, 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::EachOpponent),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::EachOpponent),
                    ]))),
                )],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card()
    .creating(&[&FOOD]);
