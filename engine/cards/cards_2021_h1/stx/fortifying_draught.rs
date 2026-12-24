// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortifying Draught {G}
//! Instant
//!
//! You gain 2 life. Target creature gets +X/+X until end of turn, where X is the amount of life you
//! gained this turn.
// End of the generated card header.
// Phase draft 94085b147839: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FortifyingDraught
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            gain_life(you(), 2),
            modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                    &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
