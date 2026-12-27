// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of the Gargantuan {2}{G}
//! Sorcery
//!
//! Look at the top four cards of your library. You may reveal a creature card and/or a land card
//! from among them and put the revealed cards into your hand. Put the rest on the bottom of your
//! library in any order.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfTheGargantuan
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        4,
        Taken::ChooseThen(
            const {
                &Choose {
                    count: 1,
                    up_to: true,
                    filter: creature(),
                    to: PutTo::Hand { reveal: true },
                    different: None,
                }
            },
            const {
                &Choose {
                    count: 1,
                    up_to: true,
                    filter: land(),
                    to: PutTo::Hand { reveal: true },
                    different: None,
                }
            },
        ),
        LibraryOrder::Any,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("With no land among the four, only the creature card is offered")
                .battlefield(P0, &[Card::Forest; 3])
                .hand(P0, &[Card::GiftOfTheGargantuan])
                .library(
                    P0,
                    &[
                        Prop::GreenCreature,
                        Prop::Instant,
                        Prop::Instant,
                        Prop::Instant,
                    ],
                )
                .actions(&[
                    ME.casts(Card::GiftOfTheGargantuan),
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Hand, Prop::GreenCreature, 1),
                    ME.has_cards(Zone::Library, 3),
                ]),
        ];
}
