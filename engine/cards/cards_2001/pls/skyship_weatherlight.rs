// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyship Weatherlight {4}
//! Legendary Artifact
//!
//! When Skyship Weatherlight enters, search your library for any number of artifact and/or creature
//! cards, exile them, then shuffle.
//! {4}, {T}: Choose a card at random that was exiled with Skyship Weatherlight. Put that card into
//! its owner's hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshipWeatherlight
    .abilities(&[
        when_enters(&Effect::Search {
            player: you(),
            filter: Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            count: Amount::Fixed(u8::MAX),
            found: Found::ExileWithThis,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&sequence(&[
            choose_at_random(exiled_with_this()),
            return_to_hand(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    // With one card exiled with it, the random choice has one answer.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new("the exiled card returns to hand")
        .permanents(
            P0,
            &[Permanent::new(Card::SkyshipWeatherlight).exiled_with(&[Prop::Vanilla])],
        )
        .battlefield(
            P0,
            &[Card::Island, Card::Island, Card::Island, Card::Island],
        )
        .actions(&[
            Action::activate(P0, Card::SkyshipWeatherlight, 1),
            Action::Resolve,
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
        ])];
}
