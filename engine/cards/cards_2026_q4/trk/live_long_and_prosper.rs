// Generated from the card store by `just card header`: notes go below the end marker.
//! Live Long and Prosper {5}{W}{U}
//! Sorcery
//!
//! This spell can't be countered.
//! Double your life total. Draw cards equal to the number of cards in your hand. You have no
//! maximum hand size until your next turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiveLongAndProsper
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell().effect(&sequence(&[
            set_life(you(), Amount::Times(2, &Amount::Life(you()))),
            Effect::Draw {
                player: you(),
                count: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
                    when: When::AsUsual,
                },
                Duration::UntilYourNextTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::LiveLongAndProsper;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("life doubles and the hand doubles")
        .hand(P0, &[SELF, Card::Island, Card::Island])
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .library(P0, &[Card::Island; 4])
        .actions(&[
            ME.casts(SELF),
            Resolve,
            ME.life(40),
            ME.has(Zone::Hand, Card::Island, 4),
        ])];
}
