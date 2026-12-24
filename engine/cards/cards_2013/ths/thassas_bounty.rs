// Generated from the card store by `just card header`: notes go below the end marker.
//! Thassa's Bounty {5}{U}
//! Sorcery
//!
//! Draw three cards. Target player mills three cards.
// End of the generated card header.
// Provisional (unread 49565032003a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThassasBounty
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[draw(you(), 3), mill(target_player(), 3)]))])
    .card();
