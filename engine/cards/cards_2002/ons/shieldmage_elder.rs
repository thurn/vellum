// Generated from the card store by `just card header`: notes go below the end marker.
//! Shieldmage Elder {5}{W}
//! Creature — Human Cleric Wizard, 2/3
//!
//! Tap two untapped Clerics you control: Prevent all damage target creature would deal this turn.
//! Tap two untapped Wizards you control: Prevent all damage target spell would deal this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

const TAP_CLERICS: Cost = Cost::of_parts(&[CostPart::Chosen(
    CostAction::Tap,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Subtype(Subtype::Cleric),
            Filter::Whose(&Players::You),
        ]),
        other: false,
        measure: Measure::Count(2),
    },
)]);

const TAP_WIZARDS: Cost = Cost::of_parts(&[CostPart::Chosen(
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
)]);

const PREVENT: Effect = prevent_damage(
    Recipients::Permanents(target()),
    Prevention::All,
    None,
    PreventSide::By,
    false,
);

pub static CARD: CardDef = Printed::ShieldmageElder
    .abilities(&[
        Ability::activated(TAP_CLERICS)
            .target(&TargetSpec::creature())
            .effect(&PREVENT),
        Ability::activated(TAP_WIZARDS)
            .target(&TargetSpec::spell())
            .effect(&PREVENT),
    ])
    .card();
