// Generated from the card store by `just card header`: notes go below the end marker.
//! Turbulent Dreams {U}{U}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard X cards.
//! Return X target nonland permanents to their owners' hands.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurbulentDreams
    .additional_cost(&[CostPart::discard_x()])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
