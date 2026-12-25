// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Behemoth {3}{G}{G}
//! Creature — Elemental, 4/4
//!
//! Tap an untapped creature you control: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 480123ed5ba0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::LlanowarBehemoth
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
