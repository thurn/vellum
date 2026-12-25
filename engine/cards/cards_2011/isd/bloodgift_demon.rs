// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodgift Demon {3}{B}{B}
//! Creature — Demon, 5/4
//!
//! Flying
//! At the beginning of your upkeep, target player draws a card and loses 1 life.
// End of the generated card header.
// Provisional (unread 6c09637944ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodgiftDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 1),
                lose_life(target_player(), 1),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
