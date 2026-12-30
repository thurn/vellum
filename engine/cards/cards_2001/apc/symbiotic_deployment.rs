// Generated from the card store by `just card header`: notes go below the end marker.
//! Symbiotic Deployment {2}{G}
//! Enchantment
//!
//! Skip your draw step.
//! {1}, Tap two untapped creatures you control: Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SymbioticDeployment
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(2),
                },
            )],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
