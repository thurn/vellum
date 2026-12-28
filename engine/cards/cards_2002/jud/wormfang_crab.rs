// Generated from the card store by `just card header`: notes go below the end marker.
//! Wormfang Crab {3}{U}
//! Creature — Nightmare Crab, 3/6
//!
//! This creature can't be blocked.
//! When this creature enters, an opponent chooses a permanent you control other than this creature
//! and exiles it.
//! When this creature leaves the battlefield, return the exiled card to the battlefield under its
//! owner's control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WormfangCrab
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        when_enters(&sequence(&[
            choose_value(you(), ChosenKind::Opponent),
            choose(
                Players::Chosen,
                Objects::Other(&permanents(yours())),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile_linked(those()),
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the opponent exiles another permanent until the Crab leaves")
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[Card::WormfangCrab])
                .actions(&[
                    ME.casts(Card::WormfangCrab),
                    Resolve,
                    Resolve,
                    THEM.picks(Card::Forest),
                    ME.has(Zone::Exile, Card::Forest, 1),
                    ME.controls(Card::WormfangCrab, 1),
                ]),
        ];
}
