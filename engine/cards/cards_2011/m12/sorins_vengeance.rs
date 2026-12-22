// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin's Vengeance {4}{B}{B}{B}
//! Sorcery
//!
//! Sorin's Vengeance deals 10 damage to target player or planeswalker and you gain 10 life.
// End of the generated card header.
// Phase draft a36acddcc661: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorinsVengeance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            deal_damage_to_any_target(10),
            gain_life(you(), 10),
        ]))])
    .card();
