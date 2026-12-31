// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Tide {X}{U}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard X creature cards.
//! Return X target creatures to their owners' hands.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherTide
    .additional_cost(&[CostPart::Chosen(
        CostAction::Discard,
        Chosen {
            zone: Zone::Hand,
            filter: Filter::Types(Types::CREATURE),
            other: false,
            measure: Measure::ExactlyX,
        },
    )])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .card();
