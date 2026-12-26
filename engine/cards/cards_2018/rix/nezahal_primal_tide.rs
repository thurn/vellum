// Generated from the card store by `just card header`: notes go below the end marker.
//! Nezahal, Primal Tide {5}{U}{U}
//! Legendary Creature — Elder Dinosaur, 7/7
//!
//! This spell can't be countered.
//! You have no maximum hand size.
//! Whenever an opponent casts a noncreature spell, draw a card.
//! Discard three cards: Exile Nezahal. Return it to the battlefield tapped under its owner's
//! control at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::NezahalPrimalTide
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(Players::EachOpponent, noncreature()))
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(3),
            },
        )]))
        .effect(&sequence(&[exile(this()), delay_with(4, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(carried_object())
            }),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
