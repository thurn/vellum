// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven's Crime {B}
//! Sorcery
//!
//! Target player discards a card.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (unread 7f1fc1db0e2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavensCrime
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 1))])
    .casting(&[CastingOption::Retrace])
    .card();
