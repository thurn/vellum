// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Bloodboiler {R}{R}{R}
//! Creature — Dwarf, 2/2
//!
//! Tap an untapped Dwarf you control: Target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 1ebf182e250c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::DwarvenBloodboiler
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Dwarf),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
