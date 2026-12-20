// Generated from the card store by `just card header`: notes go below the end marker.
//! Boon of Erebos {B}
//! Instant
//!
//! Target creature gets +2/+0 until end of turn. Regenerate it. You lose 2 life.
// End of the generated card header.
// Phase draft cc9923072bbf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoonOfErebos
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            regenerate(target()),
            lose_life(you(), 2),
        ]))])
    .card();
