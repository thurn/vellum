// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamspoiler Witches {3}{B}
//! Creature — Faerie Wizard, 2/2
//!
//! Flying
//! Whenever you cast a spell during an opponent's turn, you may have target creature get -1/-1
//! until end of turn.
// End of the generated card header.
// Provisional (unread d748a5d8bee2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamspoilerWitches
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::EachOpponent))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &modify(
                    target(),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                ),
            )),
    ])
    .card();
