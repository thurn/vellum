// Generated from the card store by `just card header`: notes go below the end marker.
//! Iridian Maelstrom {W}{U}{B}{R}{G}
//! Sorcery
//!
//! Destroy each creature that isn't all colors.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IridianMaelstrom
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::ColorCount(5)),
    ]))))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Only the creature that is all colors survives")
                .interaction(&[Card::TransguildCourier])
                .hand(P0, &[Card::IridianMaelstrom])
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Island,
                        Card::Swamp,
                        Card::Mountain,
                        Card::Forest,
                    ],
                )
                .battlefield(
                    P1,
                    &[Card::TransguildCourier, Card::Watchwolf, Card::Ornithopter],
                )
                .actions(&[
                    ME.casts(Card::IridianMaelstrom),
                    Resolve,
                    THEM.controls(Card::TransguildCourier, 1),
                    THEM.controls(Card::Watchwolf, 0),
                    THEM.controls(Card::Ornithopter, 0),
                ]),
        ];
}
