// Generated from the card store by `just card header`: notes go below the end marker.
//! Redcap Raiders {2}{R}
//! Creature — Goblin Warrior, 3/2
//!
//! Whenever this creature attacks, you may tap an untapped non-Human creature you control. If you
//! do, this creature gets +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::RedcapRaiders
    .abilities(&[whenever_attacks(&sequence(&[
        may_pay_cost(
            you(),
            Cost::of(
                ManaCost::NONE,
                &[CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Subtype(Subtype::Human)),
                            Filter::Whose(&Players::You),
                        ]),
                        other: false,
                        measure: Measure::Count(1),
                    },
                )],
            ),
        ),
        if_then(
            if_you_do(),
            &modify(
                this(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
