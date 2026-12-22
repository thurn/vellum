// Generated from the card store by `just card header`: notes go below the end marker.
//! Taste of Blood {B}
//! Sorcery
//!
//! Taste of Blood deals 1 damage to target player or planeswalker and you gain 1 life.
// End of the generated card header.
// Phase draft 5a0f17fe9c15: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TasteOfBlood
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            gain_life(you(), 1),
        ]))])
    .card();
