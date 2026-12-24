// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin's Vengeance {4}{B}{B}{B}
//! Sorcery
//!
//! Sorin's Vengeance deals 10 damage to target player or planeswalker and you gain 10 life.
// End of the generated card header.
// Provisional (unread a36acddcc661, rulings, ui): `just set debt` says what is left to settle.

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
