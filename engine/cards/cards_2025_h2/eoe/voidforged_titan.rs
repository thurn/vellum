// Generated from the card store by `just card header`: notes go below the end marker.
//! Voidforged Titan {4}{B}
//! Artifact Creature — Robot Warrior, 5/4
//!
//! Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn
//! or a spell was warped this turn, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidforgedTitan
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::VOID)
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card();
