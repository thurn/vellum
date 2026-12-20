// Generated from the card store by `just card header`: notes go below the end marker.
//! Raking Claws {1}{R}
//! Instant
//!
//! Target creature gains double strike until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 5cf8c040758a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakingClaws
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
