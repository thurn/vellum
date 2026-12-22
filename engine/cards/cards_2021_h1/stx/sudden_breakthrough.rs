// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Breakthrough {1}{R}
//! Instant
//!
//! Target creature gets +2/+0 and gains first strike until end of turn.
//! Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any
//! color.")
// End of the generated card header.
// Phase draft f2ee0c09fadf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SuddenBreakthrough
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &TREASURE, 1),
        ]))])
    .card()
    .creating(&[&TREASURE]);
