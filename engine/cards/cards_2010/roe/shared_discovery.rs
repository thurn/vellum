// Generated from the card store by `just card header`: notes go below the end marker.
//! Shared Discovery {U}
//! Sorcery
//!
//! As an additional cost to cast this spell, tap four untapped creatures you control.
//! Draw three cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SharedDiscovery
    .additional_cost(&[CostPart::tap_n(
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        4,
    )])
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Shared Discovery taps four creatures, one of them summoning sick")
                .hand(P0, &[Card::SharedDiscovery])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Prop::Vanilla,
                        Prop::Flier,
                        Prop::GreenCreature,
                    ],
                )
                .permanents(P0, &[Permanent::new(Prop::GreenWhiteCreature).sick()])
                .library(P0, &[Card::Island, Card::Island, Card::Island])
                .actions(&[
                    ME.casts(Card::SharedDiscovery),
                    ME.picks(Prop::Vanilla),
                    ME.picks(Prop::Flier),
                    ME.picks(Prop::GreenCreature),
                    Resolve,
                    ME.tapped(Prop::Vanilla, 1),
                    ME.tapped(Prop::Flier, 1),
                    ME.tapped(Prop::GreenCreature, 1),
                    ME.tapped(Prop::GreenWhiteCreature, 1),
                    ME.has(Zone::Hand, Card::Island, 3),
                ]),
        ];
}
