// Generated from the card store by `just card header`: notes go below the end marker.
//! Wormfang Manta {5}{U}{U}
//! Creature — Nightmare Fish Beast, 6/1
//!
//! Flying
//! When this creature enters, you skip your next turn.
//! When this creature leaves the battlefield, you take an extra turn after this one.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_TURN: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipTurn(you()));

pub static CARD: CardDef = Printed::WormfangManta
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&Effect::Keyword(&SKIP_TURN)),
        Ability::triggered(&Trigger::LEAVES).effect(&extra_turn(you())),
    ])
    .card();
