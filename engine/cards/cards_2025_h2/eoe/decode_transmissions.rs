// Generated from the card store by `just card header`: notes go below the end marker.
//! Decode Transmissions {2}{B}
//! Sorcery
//!
//! You draw two cards and lose 2 life.
//! Void — If a nonland permanent left the battlefield this turn or a spell was warped this turn,
//! instead you draw two cards and each opponent loses 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecodeTransmissions
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::VOID,
        &sequence(&[draw(you(), 2), lose_life(Players::EachOpponent, 2)]),
        &sequence(&[draw(you(), 2), lose_life(you(), 2)]),
    ))])
    .card();
