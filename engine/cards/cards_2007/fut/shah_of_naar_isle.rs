// Generated from the card store by `just card header`: notes go below the end marker.
//! Shah of Naar Isle {3}{R}
//! Creature — Efreet, 6/6
//!
//! Trample
//! Echo {0} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature's echo cost is paid, each opponent may draw up to three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent may draw up to three cards": each in turn order chooses a number from zero
/// to three, then draws that many.
const DRAW_UP_TO_THREE: Effect = for_each_player(
    Players::EachOpponent,
    &sequence(&[
        Effect::ChooseValue {
            player: Players::ThatPlayer,
            kind: ChosenKind::Number { min: 0, max: 3 },
            among: None,
        },
        Effect::Draw {
            player: Players::ThatPlayer,
            count: Amount::ChosenNumber,
        },
    ]),
);

pub static CARD: CardDef = Printed::ShahOfNaarIsle
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::echo(ManaCost::NONE),
        Ability::triggered(&Trigger::ECHO_PAID).effect(&DRAW_UP_TO_THREE),
    ])
    .card();
