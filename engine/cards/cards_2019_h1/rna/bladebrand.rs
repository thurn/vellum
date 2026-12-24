// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladebrand {1}{B}
//! Instant
//!
//! Target creature gains deathtouch until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread c2f731f0ca2b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bladebrand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
