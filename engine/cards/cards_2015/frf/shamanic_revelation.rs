// Generated from the card store by `just card header`: notes go below the end marker.
//! Shamanic Revelation {3}{G}{G}
//! Sorcery
//!
//! Draw a card for each creature you control.
//! Ferocious — You gain 4 life for each creature you control with power 4 or greater.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));
static FEROCIOUS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    power_at_least(4),
]));

pub static CARD: CardDef = Printed::ShamanicRevelation
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Count(&CREATURES),
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(4, &Amount::Count(&FEROCIOUS)),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop]).says_you_at(&[1])])
    .flavor_words(&[FlavorWord::last(0, "Ferocious")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REVELATION: &str = Card::ShamanicRevelation;
    const FOUR_POWER: &str = Card::AirElemental;
    const THREE_POWER: &str = Card::HillGiant;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shamanic Revelation gains 4 life only for power 4 or greater")
            .interaction(&[FOUR_POWER, THREE_POWER])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    FOUR_POWER,
                    THREE_POWER,
                ],
            )
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[REVELATION])
            .actions(&[
                ME.casts(REVELATION),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.life(24),
            ]),
        Scenario::new("Shamanic Revelation gains no life with power 3")
            .interaction(&[THREE_POWER])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    THREE_POWER,
                ],
            )
            .library(P0, &[Card::Island, Card::Island])
            .hand(P0, &[REVELATION])
            .actions(&[
                ME.casts(REVELATION),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.life(20),
            ]),
    ];
}
