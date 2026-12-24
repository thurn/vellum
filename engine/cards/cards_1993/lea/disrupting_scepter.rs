// Generated from the card store by `just card header`: notes go below the end marker.
//! Disrupting Scepter {3}
//! Artifact
//!
//! {3}, {T}: Target player discards a card. Activate only during your turn.
// End of the generated card header.
// Provisional (unread b0a1a3ea386a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisruptingScepter
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1))],
    )
    .card();
