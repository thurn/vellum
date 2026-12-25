// Generated from the card store by `just card header`: notes go below the end marker.
//! Coral Reef {U}{U}
//! Enchantment
//!
//! This enchantment enters with four polyp counters on it.
//! Sacrifice an Island: Put two polyp counters on this enchantment.
//! {U}, Tap an untapped blue creature you control, Remove a polyp counter from this enchantment:
//! Put a +0/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread a441196d5a4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::CoralReef
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Polyp,
            &Amount::Fixed(4),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Island,
        ))]))
        .effect(&add_counters(this(), CounterKind::Polyp, 2)),
        Ability::activated(Cost::of(
            mana("{U}"),
            &[
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                            Filter::Colors(Colors::BLUE),
                        ]),
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
                CostPart::remove(CounterKind::Polyp),
            ],
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusZeroPlusOne, 1)),
    ])
    .card();
