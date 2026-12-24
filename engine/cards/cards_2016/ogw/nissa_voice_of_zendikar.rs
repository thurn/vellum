// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Voice of Zendikar {1}{G}{G}
//! Legendary Planeswalker — Nissa, loyalty 3
//!
//! +1: Create a 0/1 green Plant creature token.
//! −2: Put a +1/+1 counter on each creature you control.
//! −7: You gain X life and draw X cards, where X is the number of lands you control.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Nissa, Voice of Zendikar
static PLANT: CardDef = Token::PlantToken.card();

pub static CARD: CardDef = Printed::NissaVoiceOfZendikar
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &PLANT, 1)),
        Ability::activated(Cost::loyalty(-2)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::loyalty(-7))
            .where_x()
            .effect(&sequence(&[
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
    ])
    .card()
    .creating(&[&PLANT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NISSA: &str = Card::NissaVoiceOfZendikar;

    pub const SCENARIOS: &[Scenario] = &[
        // Only the controller's lands are counted, and no other permanent of theirs.
        Scenario::new("Nissa's -7 gains life and draws for your lands")
            .permanents(
                P0,
                &[Permanent::new(NISSA).counters(CounterKind::Loyalty, 7)],
            )
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Prop::Vanilla],
            )
            .battlefield(P1, &[Card::Island, Card::Island])
            .library(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .actions(&[
                ME.activates(NISSA, 2),
                Resolve,
                ME.life(23),
                ME.has_cards(Zone::Hand, 3),
                THEM.life(20),
                THEM.has_cards(Zone::Hand, 0),
            ]),
    ];
}
