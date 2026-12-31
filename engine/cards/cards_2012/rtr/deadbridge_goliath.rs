// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadbridge Goliath {2}{G}{G}
//! Creature — Insect, 5/5
//!
//! Scavenge {4}{G}{G} ({4}{G}{G}, Exile this card from your graveyard: Put a number of +1/+1
//! counters equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadbridgeGoliath
    .abilities(&[Ability::scavenge(mana("{4}{G}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Embalmer's Tools makes Deadbridge Goliath's scavenge cost one less")
                .interaction(&[Card::EmbalmersTools, Card::SilvercoatLion])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::SilvercoatLion,
                        Card::EmbalmersTools,
                    ],
                )
                .graveyard(P0, &[Card::DeadbridgeGoliath])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::activate(P0, Card::DeadbridgeGoliath, 0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::DeadbridgeGoliath),
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::SilvercoatLion,
                        token: false,
                        power: 7,
                        toughness: 7,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Forest,
                        count: 5,
                    }),
                ]),
        ];
}
