// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Surge {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Untap that creature.
// End of the generated card header.
// Phase draft ef420a11406f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageSurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
