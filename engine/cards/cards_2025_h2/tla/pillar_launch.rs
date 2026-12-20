// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillar Launch {G}
//! Instant
//!
//! Target creature gets +2/+2 and gains reach until end of turn. Untap it.
// End of the generated card header.
// Phase draft e86a3110af58: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillarLaunch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
