// Generated from the card store by `just card header`: notes go below the end marker.
//! Approach of the Second Sun {6}{W}
//! Sorcery
//!
//! If this spell was cast from your hand and you've cast another spell named Approach of the Second
//! Sun this game, you win the game. Otherwise, put Approach of the Second Sun into its owner's
//! library seventh from the top and you gain 7 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Otherwise" covers a spell that was not cast from a hand too. A copy of it moves nowhere, since it
/// is no card, and its controller still gains the life.
pub static CARD: CardDef = Printed::ApproachOfTheSecondSun
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::All(&[
            Condition::CastFrom(Objects::This, Zone::Hand),
            Condition::CastAnotherOfThisName,
        ]),
        &win_game(you()),
        &sequence(&[
            put_into_library(this(), LibraryPosition::FromTop(7)),
            gain_life(you(), 7),
        ]),
    ))])
    .card();
