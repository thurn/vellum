// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Foundry {1}
//! Artifact
//!
//! {1}, {T}, Exile this artifact: Target player shuffles their graveyard into their library.
// End of the generated card header.
// Provisional (unread ad53f094f756, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranFoundry
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::TAP, CostPart::This(CostAction::Exile)],
    ))
    .target(&TargetSpec::player())
    .effect(&shuffle_into(
        target_player(),
        graveyard_of(&target_player()),
    ))])
    .card();
