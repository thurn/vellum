// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Ransacking {1}{R}
//! Instant
//!
//! Target creature gets +3/+2 until end of turn. Create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Phase draft f1de4e78920f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RecklessRansacking
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 2)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &TREASURE, 1),
        ]))])
    .card()
    .creating(&[&TREASURE]);
