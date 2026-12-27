// Generated from the card store by `just card header`: notes go below the end marker.
//! Firemind's Foresight {5}{U}{R}
//! Instant
//!
//! Search your library for an instant card with mana value 3, reveal it, and put it into your hand.
//! Then repeat this process for instant cards with mana values 2 and 1. Then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_3: Filter = Filter::All(&[Filter::Types(Types::INSTANT), mana_value_is(3)]);
const INSTANT_2: Filter = Filter::All(&[Filter::Types(Types::INSTANT), mana_value_is(2)]);
const INSTANT_1: Filter = Filter::All(&[Filter::Types(Types::INSTANT), mana_value_is(1)]);

pub static CARD: CardDef = Printed::FiremindsForesight
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), INSTANT_3, Found::KeepWithoutShuffle),
        reveal(those()),
        return_to_hand(those()),
        search(you(), INSTANT_2, Found::KeepWithoutShuffle),
        reveal(those()),
        return_to_hand(those()),
        search(you(), INSTANT_1, Found::KeepWithoutShuffle),
        reveal(those()),
        return_to_hand(those()),
        shuffle(you()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FORESIGHT: &str = Card::FiremindsForesight;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Firemind's Foresight finds instants of mana value 3, 2 and 1")
                .interaction(&[Card::Cancel, Card::LightningBolt])
                .hand(P0, &[FORESIGHT])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .library(
                    P0,
                    &[
                        Card::LightningBolt,
                        Card::Counterspell,
                        Card::Cancel,
                        Card::Plains,
                    ],
                )
                .actions(&[
                    ME.casts(FORESIGHT),
                    Resolve,
                    ME.picks_up_to(Card::Cancel),
                    ME.picks_up_to(Card::Counterspell),
                    ME.picks_up_to(Card::LightningBolt),
                    ME.has(Zone::Hand, Card::Cancel, 1),
                    ME.has(Zone::Hand, Card::Counterspell, 1),
                    ME.has(Zone::Hand, Card::LightningBolt, 1),
                    ME.has_cards(Zone::Library, 1),
                ]),
        ];
}
