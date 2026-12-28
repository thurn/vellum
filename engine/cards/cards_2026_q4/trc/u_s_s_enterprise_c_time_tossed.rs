// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Enterprise-C, Time-Tossed {5}
//! Legendary Artifact — Spacecraft, 6/6
//!
//! When U.S.S. Enterprise-C enters or dies, you may discard your hand. If you do, draw a card for
//! each card discarded this way.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 3+.)
//! 3+ | Flying
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = sequence(&[
    may(
        you(),
        &Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
    ),
    if_then(
        Condition::Did,
        &Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
    ),
]);

pub static CARD: CardDef = Printed::USSEnterpriseCTimeTossed
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<3>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIP: &str = Card::USSEnterpriseCTimeTossed;
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Entering, you may discard your hand and draw that many cards")
                .hand(P0, &[SHIP, Card::Forest, Card::Mountain])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(P0, &[Card::Plains, Card::Swamp, Card::Island])
                .actions(&[
                    ME.casts(SHIP),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Graveyard, Card::Forest, 1),
                    ME.has(Zone::Graveyard, Card::Mountain, 1),
                    ME.has(Zone::Hand, Card::Plains, 1),
                    ME.has(Zone::Hand, Card::Swamp, 1),
                ]),
        ];
}
