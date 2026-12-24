// Generated from the card store by `just card header`: notes go below the end marker.
//! Avalanche {X}{2}{R}{R}
//! Sorcery
//!
//! Destroy X target snow lands.
// End of the generated card header.
// Provisional (unread ddc7e6836226, rulings, ui): `just set debt` says what is left to settle.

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
