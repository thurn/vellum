// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost-Lit Redeemer {W}
//! Creature — Spirit, 1/1
//!
//! {W}, {T}: You gain 2 life.
//! Channel — {1}{W}, Discard this card: You gain 4 life.
// End of the generated card header.
// Provisional (unread 7a4af6c81fac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostLitRedeemer
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP])).effect(&gain_life(you(), 2)),
        Ability::channel(mana("{1}{W}")).effect(&gain_life(you(), 4)),
    ])
    .card();
