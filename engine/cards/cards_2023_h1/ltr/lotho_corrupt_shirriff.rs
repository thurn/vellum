// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotho, Corrupt Shirriff {W}{B}
//! Legendary Creature — Halfling Rogue, 2/1
//!
//! Whenever a player casts their second spell each turn, you lose 1 life and create a Treasure
//! token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 9bef4e02a4e0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::LothoCorruptShirriff
    .abilities(&[Ability::triggered(
        &Trigger::casts(each_player(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&sequence(&[
        lose_life(you(), 1),
        create_tokens(you(), &TREASURE, 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);
