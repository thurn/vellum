// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Guardmouse {3}{R/W}
//! Creature — Mouse Soldier, 3/4
//!
//! Valiant — Whenever this creature becomes the target of a spell or ability you control for the
//! first time each turn, it gets +1/+0 and gains first strike until end of turn. Scry 1. (Look at
//! the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranGuardmouse
    .abilities(&[Ability::triggered(
        &Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You),
    )
    .first_time_each_turn()
    .valiant()
    .effect(&sequence(&[
        modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ),
        scry(you(), 1),
    ]))])
    .card();
