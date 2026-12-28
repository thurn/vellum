// Generated from the card store by `just card header`: notes go below the end marker.
//! Trusted Advisor {U}
//! Creature — Human Advisor, 1/2
//!
//! Your maximum hand size is increased by two.
//! At the beginning of your upkeep, return a blue creature you control to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrustedAdvisor
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Plus(2)),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
