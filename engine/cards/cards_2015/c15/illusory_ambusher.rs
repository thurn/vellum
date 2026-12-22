// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusory Ambusher {4}{U}
//! Creature — Cat Illusion, 4/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Whenever this creature is dealt damage, draw that many cards.
// End of the generated card header.
// Phase draft c530780bb531: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusoryAmbusher
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card();
