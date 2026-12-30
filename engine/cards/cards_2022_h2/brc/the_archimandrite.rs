// Generated from the card store by `just card header`: notes go below the end marker.
//! The Archimandrite {2}{U}{R}{W}
//! Legendary Creature — Human Advisor, 0/5
//!
//! At the beginning of your upkeep, you gain X life, where X is the number of cards in your hand
//! minus 4.
//! Whenever you gain life, each Advisor, Artificer, and Monk you control gains vigilance and gets
//! +X/+0 until end of turn, where X is the amount of life you gained.
//! Tap three untapped Advisors, Artificers, and/or Monks you control: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

const ADVISORS_ARTIFICERS_AND_MONKS: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Advisor),
        Filter::Subtype(Subtype::Artificer),
        Filter::Subtype(Subtype::Monk),
    ]),
    yours(),
]);

pub static CARD: CardDef = Printed::TheArchimandrite
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Difference(
                    &Amount::Count(&hand_of(&Players::You)),
                    &Amount::Fixed(4),
                ),
            }),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .where_x()
            .effect(&modify(
                permanents(ADVISORS_ARTIFICERS_AND_MONKS),
                &[
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::plus_pt_by(&Amount::Carried, &Amount::Fixed(0)),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: ADVISORS_ARTIFICERS_AND_MONKS,
                other: false,
                measure: Measure::Count(3),
            },
        )]))
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The Archimandrite neither gains nor loses life with fewer than four cards",
    )
    .at(2, P1, TurnStep::End)
    .battlefield(P0, &[Card::TheArchimandrite])
    .hand(P0, &[Card::Island])
    .actions(&[advance_to(3, TurnStep::Upkeep), Resolve, ME.life(20)])];
}
