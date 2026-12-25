// Generated from the card store by `just card header`: notes go below the end marker.
//! Citanul Stalwart {G}
//! Creature — Elf Druid Soldier, 1/1
//!
//! {T}, Tap an untapped artifact or creature you control: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 2ad0926fddfa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::CitanulStalwart
    .abilities(&[Ability::mana(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            ),
        ]),
        ManaSet::any_color(1),
    )])
    .card();
