// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage's Guile {1}{U}
//! Instant
//!
//! Target creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
//! Cycling {U} ({U}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 22847021f5ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagesGuile
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::SHROUD)],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{U}")),
    ])
    .card();
