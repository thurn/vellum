// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Warleader {1}{G}{W}
//! Creature — Human Soldier Ally, */*
//!
//! Veteran Warleader's power and toughness are each equal to the number of creatures you control.
//! Tap another untapped Ally you control: This creature gains your choice of first strike,
//! vigilance, or trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::VeteranWarleader
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]),
                other: true,
                measure: Measure::Count(1),
            },
        )]))
        .effect(&modify_by_choice(
            this(),
            &[
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
