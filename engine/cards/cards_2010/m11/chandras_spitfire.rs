// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Spitfire {2}{R}
//! Creature — Elemental, 1/3
//!
//! Flying
//! Whenever an opponent is dealt noncombat damage, this creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Dealing;

const NONCOMBAT: Trigger = Trigger::player_dealt(Players::EachOpponent, Dealing::Noncombat);

pub static CARD: CardDef = Printed::ChandrasSpitfire
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&NONCOMBAT).effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
