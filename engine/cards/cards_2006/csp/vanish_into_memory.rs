// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanish into Memory {2}{W}{U}
//! Instant
//!
//! Exile target creature. You draw cards equal to that creature's power. At the beginning of your
//! next upkeep, return that card to the battlefield under its owner's control. If you do, discard
//! cards equal to that creature's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VanishIntoMemory
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                exile(target()),
                delay_carrying_with(1, Amount::Toughness(target()), those()),
                Effect::Draw {
                    player: you(),
                    count: Amount::Power(target()),
                },
            ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next()).effect(
            &sequence(&[
                put_onto_battlefield(&onto_battlefield(carried_object())),
                if_then(
                    if_you_do(),
                    &Effect::Discard {
                        player: you(),
                        count: carried(),
                    },
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VANISH: &str = Card::VanishIntoMemory;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("draws its power, then returns it and discards its toughness")
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .battlefield(P1, &[BEARS])
                .hand(P0, &[VANISH])
                .library(P0, &[Card::Island, Card::Island, Card::Island])
                .library(P1, &[Card::Island, Card::Island, Card::Island])
                .actions(&[
                    ME.casts(VANISH),
                    THEM.has(Zone::Exile, BEARS, 1),
                    ME.has_cards(Zone::Hand, 2),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    THEM.controls(BEARS, 1),
                    ME.has_cards(Zone::Hand, 0),
                    ME.has_cards(Zone::Graveyard, 3),
                ]),
        ];
}
