// Generated from the card store by `just card header`: notes go below the end marker.
//! Stroke of Genius {X}{2}{U}
//! Instant
//!
//! Target player draws X cards.
// End of the generated card header.
// Provisional (unread 6a7c367fdd5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrokeOfGenius
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Draw {
            player: target_player(),
            count: Amount::X,
        })])
    .card();
