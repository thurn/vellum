// Generated from the card store by `just card header`: notes go below the end marker.
//! Drift of Phantasms {2}{U}
//! Creature — Spirit, 0/5
//!
//! Defender (This creature can't attack.)
//! Flying
//! Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DriftOfPhantasms
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[Ability::transmute(mana("{1}{U}{U}"))])
    .card();
