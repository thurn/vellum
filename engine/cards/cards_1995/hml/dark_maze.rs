// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Maze {4}{U}
//! Creature — Wall, 4/5
//!
//! Defender (This creature can't attack.)
//! {0}: This creature can attack this turn as though it didn't have defender. Exile it at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (unread 3668d12f6957, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkMaze
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&sequence(&[
            Effect::ChangeRule {
                rule: &attack_despite_defender(Objects::This),
                duration: Duration::EndOfTurn,
            },
            delay_with(1, this()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
