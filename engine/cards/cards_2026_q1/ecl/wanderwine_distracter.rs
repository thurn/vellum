// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderwine Distracter {3}{U}
//! Creature — Merfolk Wizard, 4/3
//!
//! Whenever this creature becomes tapped, target creature an opponent controls gets -3/-0 until end
//! of turn.
// End of the generated card header.
// Phase draft 0d9f531948f4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderwineDistracter
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
