// Generated from the card store by `just card header`: notes go below the end marker.
//! Ob Nixilis's Cruelty {2}{B}
//! Instant
//!
//! Target creature gets -5/-5 until end of turn. If that creature would die this turn, exile it
//! instead.
// End of the generated card header.
// Phase draft 80441750edd6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObNixilissCruelty
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-5, -5)],
                Duration::EndOfTurn,
            ),
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
