// Generated from the card store by `just card header`: notes go below the end marker.
//! Codex Shredder {1}
//! Artifact
//!
//! {T}: Target player mills a card. (They put the top card of their library into their graveyard.)
//! {5}, {T}, Sacrifice this artifact: Return target card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 2443b514f5c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CodexShredder
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 1)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
