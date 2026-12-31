// Generated from the card store by `just card header`: notes go below the end marker.
//! Song of Blood {1}{R}
//! Sorcery
//!
//! Mill four cards. Whenever a creature attacks this turn, it gets +1/+0 until end of turn for each
//! creature card put into your graveyard this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SongOfBlood
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Mill {
                player: you(),
                count: Amount::Fixed(4),
            },
            delay_carrying(
                1,
                // Only the cards that reached the graveyard count.
                Amount::Count(&Objects::Matching(
                    &Objects::Those,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InZone(Zone::Graveyard),
                    ]),
                )),
            ),
        ])),
        Ability::triggered(
            &const {
                Trigger::of(TriggerEvent::Attacks, Subject::A(creature()))
                    .until(Duration::EndOfTurn)
            },
        )
        .effect(&modify(
            that_card(),
            &[Modification::plus_pt_by(&carried(), &Amount::Fixed(0))],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Two creature cards milled give each attacker +2/+0")
                .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::GoblinPiker])
                .hand(P0, &[Card::SongOfBlood])
                .library(
                    P0,
                    &[
                        Card::GoblinPiker,
                        Card::Mountain,
                        Card::GoblinPiker,
                        Card::Mountain,
                    ],
                )
                .actions(&[
                    ME.casts(Card::SongOfBlood),
                    Resolve,
                    ME.passes(),
                    ME.attacks_with(Card::GoblinPiker),
                    Resolve,
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                ]),
        ];
}
