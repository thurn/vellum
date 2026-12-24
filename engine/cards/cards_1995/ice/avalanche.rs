// Generated from the card store by `just card header`: notes go below the end marker.
//! Avalanche {X}{2}{R}{R}
//! Sorcery
//!
//! Destroy X target snow lands.
// End of the generated card header.
// Phase draft ddc7e6836226: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Avalanche
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::SNOW),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
