// Generated from the card store by `just card header`: notes go below the end marker.
//! Catapult Master {3}{W}{W}
//! Creature — Human Soldier, 3/3
//!
//! Tap five untapped Soldiers you control: Exile target creature.
// End of the generated card header.
// Provisional (unread 70b8bd63f970, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::CatapultMaster
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Soldier),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(5),
        },
    )]))
    .target(&TargetSpec::creature())
    .effect(&exile(target()))])
    .card();
