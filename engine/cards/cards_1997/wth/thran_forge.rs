// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Forge {3}
//! Artifact
//!
//! {2}: Until end of turn, target nonartifact creature gets +1/+0 and becomes an artifact in
//! addition to its other types.
// End of the generated card header.
// Provisional (unread 93df1ae26cec, rulings, ui): `just set debt` says what is left to settle.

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
