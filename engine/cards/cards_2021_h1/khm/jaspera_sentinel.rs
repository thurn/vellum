// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaspera Sentinel {G}
//! Creature — Elf Rogue, 1/2
//!
//! Reach
//! {T}, Tap an untapped creature you control: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 4b252d033ec5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::JasperaSentinel
    .keywords(Keywords::REACH)
    .abilities(&[Ability::mana(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            ),
        ]),
        ManaSet::any_color(1),
    )])
    .card();
