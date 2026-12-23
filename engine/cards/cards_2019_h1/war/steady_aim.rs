// Generated from the card store by `just card header`: notes go below the end marker.
//! Steady Aim {1}{G}
//! Instant
//!
//! Untap target creature. It gets +1/+4 and gains reach until end of turn.
// End of the generated card header.
// Phase draft ebc5c50bd665: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteadyAim
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 4),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
