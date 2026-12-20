// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Constrictor {3}{G}
//! Creature — Snake, 2/2
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! {T}: Target black creature gets -2/-0 until end of turn.
// End of the generated card header.
// Phase draft d7ab84b1615e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanConstrictor
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
