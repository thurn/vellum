// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Shatter {X}{B}{B}
//! Sorcery
//!
//! Target player discards X cards at random.
// End of the generated card header.
// Provisional (unread 11a76597e76e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindShatter
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard_at_random(target_player(), Amount::X))])
    .card();
