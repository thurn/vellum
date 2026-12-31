// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Gust {1}{U}
//! Instant
//!
//! Choose target spell or permanent that's red or green. Its owner puts it on their choice of the
//! top or bottom of their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherGust
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::SpellOrPermanent,
            Filter::Colors(Colors::RED.union(Colors::GREEN)),
        ))
        .effect(&put_into_library(target(), LibraryPosition::TopOrBottom))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Aether Gust puts a green creature into its owner's library")
                .interaction(&[Card::BarkhideTroll])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[Card::BarkhideTroll, Card::AetherGust])
                .library(P0, &[])
                .library(P1, &[])
                .actions(&[
                    Action::cast(P0, Card::BarkhideTroll),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::AetherGust),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::AetherGust),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::BarkhideTroll,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Library,
                        card: None,
                        count: 1,
                    }),
                ]),
        ];
}
