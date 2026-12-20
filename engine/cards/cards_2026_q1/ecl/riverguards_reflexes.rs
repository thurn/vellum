// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverguard's Reflexes {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 and gains first strike until end of turn. Untap it.
// End of the generated card header.
// Phase draft 79c2217793ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverguardsReflexes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
