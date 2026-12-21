// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran's Reflexes {W}
//! Instant
//!
//! Target creature gets +1/+1 until end of turn. Untap that creature.
// End of the generated card header.
// Phase draft 4892fafdfef7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteransReflexes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
