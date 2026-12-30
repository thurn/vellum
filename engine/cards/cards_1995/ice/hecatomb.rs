// Generated from the card store by `just card header`: notes go below the end marker.
//! Hecatomb {1}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, sacrifice this enchantment unless you sacrifice four creatures.
//! Tap an untapped Swamp you control: This enchantment deals 1 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::Hecatomb
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice_n(Filter::Types(Types::CREATURE), 4)]),
            ),
            if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
