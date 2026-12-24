// Generated from the card store by `just card header`: notes go below the end marker.
//! Scepter of Fugue {B}{B}
//! Artifact
//!
//! {1}{B}, {T}: Target player discards a card. Activate only during your turn.
// End of the generated card header.
// Provisional (unread 26a39127260b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScepterOfFugue
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
