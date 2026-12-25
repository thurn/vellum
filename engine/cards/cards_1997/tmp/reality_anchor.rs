// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Anchor {1}{G}
//! Instant
//!
//! Target creature loses shadow until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 1fdd3199d061, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealityAnchor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::LoseKeywords(Keywords::SHADOW)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
