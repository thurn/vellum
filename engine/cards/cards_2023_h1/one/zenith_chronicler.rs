// Generated from the card store by `just card header`: notes go below the end marker.
//! Zenith Chronicler {2}
//! Artifact Creature — Phyrexian Construct, 3/1
//!
//! Whenever a player casts their first multicolored spell each turn, each other player draws a
//! card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZenithChronicler
    .abilities(&[Ability::triggered(
        &Trigger::casts(each_player(), Filter::Multicolored)
            .numbered(CastNumber::ByCasterMatching(1)),
    )
    .effect(&draw(Players::EachOther(&Players::ThatPlayer), 1))])
    .card();
