// Generated from the card store by `just card header`: notes go below the end marker.
//! Aphetto Grifter {2}{U}
//! Creature — Human Wizard, 1/1
//!
//! Tap two untapped Wizards you control: Tap target permanent.
// End of the generated card header.
// Provisional (unread a0a45792b9a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::AphettoGrifter
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Wizard),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
    .effect(&Effect::Tap(target()))])
    .card();
