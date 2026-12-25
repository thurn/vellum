// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Broker {3}{U}
//! Creature — Octopus, 2/2
//!
//! {T}: Target player draws two cards, then discards two cards.
// End of the generated card header.
// Provisional (unread 0fb9d128fdf6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidBroker
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 2),
            discard(target_player(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
