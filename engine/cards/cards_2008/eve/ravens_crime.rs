// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven's Crime {B}
//! Sorcery
//!
//! Target player discards a card.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Phase draft 7f1fc1db0e2e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavensCrime
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 1))])
    .casting(&[CastingOption::Retrace])
    .card();
