// Generated from the card store by `just card header`: notes go below the end marker.
//! Pack Attack {2}{R}
//! Instant
//!
//! Attacking creatures get +X/+0 until end of turn, where X is the number of players being
//! attacked.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::PLAYERS_BEING_ATTACKED;

pub static CARD: CardDef = Printed::PackAttack
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[creature(), Filter::Attacking])),
            &[Modification::plus_pt_by(
                &PLAYERS_BEING_ATTACKED,
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
