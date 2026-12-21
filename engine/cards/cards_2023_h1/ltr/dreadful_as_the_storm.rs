// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadful as the Storm {2}{U}
//! Instant
//!
//! Target creature has base power and toughness 5/5 until end of turn. The Ring tempts you.
// End of the generated card header.
// Phase draft 69c15db8e240: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadfulAsTheStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(5),
                    &Amount::Fixed(5),
                )],
                Duration::EndOfTurn,
            ),
            ring_tempts(you()),
        ]))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
