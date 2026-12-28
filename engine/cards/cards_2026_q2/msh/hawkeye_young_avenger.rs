// Generated from the card store by `just card header`: notes go below the end marker.
//! Hawkeye, Young Avenger {3}{R}
//! Legendary Creature — Human Archer Hero, 2/4
//!
//! Reach
//! If a source you control would deal noncombat damage to an opponent or a permanent an opponent
//! controls, instead it deals that much damage plus X, where X is Hawkeye's power.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DamageMatch, Replaced, Rewrite};

static NONCOMBAT: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::You),
    to: Some(Recipients::Both(
        Players::EachOpponent,
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Whose(&Players::EachOpponent),
        },
    )),
    combat: Some(false),
};

pub static CARD: CardDef = Printed::HawkeyeYoungAvenger
    .keywords(Keywords::REACH)
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&NONCOMBAT),
        rewrite: Rewrite::PlusAmount(&Amount::Power(Objects::This)),
    })])
    .card();
