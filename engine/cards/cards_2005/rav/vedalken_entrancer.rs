// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Entrancer {3}{U}
//! Creature — Vedalken Wizard, 1/4
//!
//! {U}, {T}: Target player mills two cards.
// End of the generated card header.
// Provisional (unread 418fc57fb75b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenEntrancer
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 2))],
    )
    .card();
