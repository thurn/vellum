// Generated from the card store by `just card header`: notes go below the end marker.
//! Clear a Path {R}
//! Sorcery
//!
//! Destroy target creature with defender.
// End of the generated card header.
// Provisional (unread 801e542b0de5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClearAPath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::DEFENDER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
