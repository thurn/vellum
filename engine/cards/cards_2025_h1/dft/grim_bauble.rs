// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Bauble {B}
//! Artifact
//!
//! When this artifact enters, target creature an opponent controls gets -2/-2 until end of turn.
//! {2}{B}, {T}, Sacrifice this artifact: Surveil 2. (Look at the top two cards of your library,
//! then put any number of them into your graveyard and the rest on top of your library in any
//! order.)
// End of the generated card header.
// Phase draft acac9202f81b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimBauble
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&surveil(you(), 2)),
    ])
    .card();
