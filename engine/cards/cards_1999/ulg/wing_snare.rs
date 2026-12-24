// Generated from the card store by `just card header`: notes go below the end marker.
//! Wing Snare {2}{G}
//! Sorcery
//!
//! Destroy target creature with flying.
// End of the generated card header.
// Provisional (unread f16e07ba7774, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingSnare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
