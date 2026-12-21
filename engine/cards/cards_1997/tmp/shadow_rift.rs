// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Rift {U}
//! Instant
//!
//! Target creature gains shadow until end of turn. (It can block or be blocked by only creatures
//! with shadow.)
//! Draw a card.
// End of the generated card header.
// Phase draft 73e04eebca6d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowRift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::SHADOW)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
