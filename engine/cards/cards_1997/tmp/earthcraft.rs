// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthcraft {1}{G}
//! Enchantment
//!
//! Tap an untapped creature you control: Untap target basic land.
// End of the generated card header.
// Provisional (unread b639b9cf75dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::Earthcraft
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
    ))
    .effect(&Effect::Untap(target()))])
    .card();
