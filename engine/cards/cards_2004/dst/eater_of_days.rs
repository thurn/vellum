// Generated from the card store by `just card header`: notes go below the end marker.
//! Eater of Days {4}
//! Artifact Creature — Leviathan, 9/8
//!
//! Flying, trample
//! When this creature enters, you skip your next two turns.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_TURN: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipTurn(you()));

pub static CARD: CardDef = Printed::EaterOfDays
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[when_enters(&sequence(&[
        Effect::Keyword(&SKIP_TURN),
        Effect::Keyword(&SKIP_TURN),
    ]))])
    .card();
