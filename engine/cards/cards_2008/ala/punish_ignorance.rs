// Generated from the card store by `just card header`: notes go below the end marker.
//! Punish Ignorance {W}{U}{U}{B}
//! Instant
//!
//! Counter target spell. Its controller loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (unread 1d2aa08be131, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PunishIgnorance
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            lose_life(controller_of(target()), 3),
            gain_life(you(), 3),
        ]))])
    .card();
