// Generated from the card store by `just card header`: notes go below the end marker.
//! Seton, Krosan Protector {G}{G}{G}
//! Legendary Creature — Centaur Druid, 2/2
//!
//! Tap an untapped Druid you control: Add {G}.
// End of the generated card header.
// Provisional (unread ba8cde3a3a17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SetonKrosanProtector
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Druid),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )]),
        ManaSet::one(ManaColor::Green),
    )])
    .card();
