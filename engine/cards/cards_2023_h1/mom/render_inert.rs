// Generated from the card store by `just card header`: notes go below the end marker.
//! Render Inert {2}{B}
//! Sorcery
//!
//! Remove up to five counters from target permanent.
//! Draw a card.
// End of the generated card header.
// Provisional (unread b80ecf56f9ec, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenderInert
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            remove_up_to_counters(target(), None, 5),
            draw(you(), 1),
        ]))])
    .card();
