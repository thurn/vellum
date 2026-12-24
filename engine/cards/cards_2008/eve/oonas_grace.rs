// Generated from the card store by `just card header`: notes go below the end marker.
//! Oona's Grace {2}{U}
//! Instant
//!
//! Target player draws a card.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (unread 5ecf8a596aa1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OonasGrace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 1))])
    .casting(&[CastingOption::Retrace])
    .card();
