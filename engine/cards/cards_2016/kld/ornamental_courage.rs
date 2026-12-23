// Generated from the card store by `just card header`: notes go below the end marker.
//! Ornamental Courage {G}
//! Instant
//!
//! Untap target creature. It gets +1/+3 until end of turn.
// End of the generated card header.
// Phase draft c077e87c7b17: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrnamentalCourage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::ModifyPt(1, 3)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
