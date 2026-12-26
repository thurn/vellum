// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkpact {B}{B}{B}
//! Sorcery
//!
//! Remove this card from your deck before playing if you're not playing for ante.
//! You own target card in the ante. Exchange that card with the top card of your library.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Darkpact
    .abilities(&[
        Ability::ONLY_FOR_ANTE,
        Ability::spell()
            .target(&TargetSpec::ante_card(Filter::Any))
            .effect(&sequence(&[
                Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::BecomeOwner {
                    player: Players::You,
                    cards: target(),
                })),
                Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ExchangeWithLibraryTop(
                    target(),
                ))),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DARKPACT: &str = Card::Darkpact;

    /// A player who casts the card with a card of each player in the ante.
    const CAST: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Swamp; 3])
        .hand(P0, &[DARKPACT])
        .ante(P0, &[Card::Mountain])
        .ante(P1, &[Prop::GreenCreature]);

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("An opponent's anted card changes places with the top card of your library")
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.casts(DARKPACT),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.library_top(&[Prop::GreenCreature, Card::Island]),
                ME.has_cards(Zone::Library, 2),
                ME.has(Zone::Ante, Card::Plains, 1),
                ME.has(Zone::Ante, Card::Mountain, 1),
                ME.has_cards(Zone::Ante, 2),
                THEM.has_cards(Zone::Ante, 0),
            ]),
        CAST.titled("Your own anted card changes places with the top card of your library")
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.casts(DARKPACT),
                ME.targets(Card::Mountain),
                Resolve,
                ME.library_top(&[Card::Mountain, Card::Island]),
                ME.has(Zone::Ante, Card::Plains, 1),
                ME.has_cards(Zone::Ante, 1),
                THEM.has(Zone::Ante, Prop::GreenCreature, 1),
            ]),
        // CR 701.12a: "if the entire exchange can't be completed, no part of the exchange occurs."
        CAST.titled("With an empty library you own the card and it stays in the ante")
            .library(P0, &[])
            .actions(&[
                ME.casts(DARKPACT),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.has(Zone::Ante, Prop::GreenCreature, 1),
                ME.has(Zone::Ante, Card::Mountain, 1),
                ME.has_cards(Zone::Library, 0),
                THEM.has_cards(Zone::Ante, 0),
            ]),
    ];
}
