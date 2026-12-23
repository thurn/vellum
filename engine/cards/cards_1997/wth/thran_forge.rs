// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Forge {3}
//! Artifact
//!
//! {2}: Until end of turn, target nonartifact creature gets +1/+0 and becomes an artifact in
//! addition to its other types.
// End of the generated card header.
// Phase draft 93df1ae26cec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranForge
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddTypes(Types::ARTIFACT),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
