// Generated from the card store by `just card header`: notes go below the end marker.
//! Sands of Delirium {3}
//! Artifact
//!
//! {X}, {T}: Target player mills X cards.
// End of the generated card header.
// Provisional (unread 8154b8b25bf0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandsOfDelirium
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::X,
            })],
    )
    .card();
