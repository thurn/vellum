// Generated from the card store by `just card header`: notes go below the end marker.
//! Mordenkainen {4}{U}{U}
//! Legendary Planeswalker — Mordenkainen, loyalty 5
//!
//! +2: Draw two cards, then put a card from your hand on the bottom of your library.
//! −2: Create a blue Dog Illusion creature token with "This token's power and toughness are each
//! equal to twice the number of cards in your hand."
//! −10: Exchange your hand and library, then shuffle. You get an emblem with "You have no maximum
//! hand size."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

const TWICE_YOUR_HAND: Amount = Amount::Times(2, &Amount::Count(&hand_of(&Players::You)));

static DOG_ILLUSION: CardDef = Token::DogIllusionToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&TWICE_YOUR_HAND, &TWICE_YOUR_HAND)],
    })])
    .card();

static EMBLEM: CardDef = card(
    "Mordenkainen Emblem",
    &[Face::EMPTY.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
        when: When::AsUsual,
    })])],
);

pub static CARD: CardDef = Printed::Mordenkainen
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
            draw(you(), 2),
            Effect::ChooseCards {
                player: you(),
                among: cards_in(Zone::Hand, &Players::You, Filter::Any),
                count: Amount::Fixed(1),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::PutOnBottom),
            },
            put_into_library(those(), LibraryPosition::Bottom),
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &DOG_ILLUSION, 1)),
        Ability::activated(Cost::loyalty(-10)).effect(&sequence(&[
            Effect::Bring(Bring::ExchangeHandAndLibrary(Players::You)),
            shuffle(you()),
            get_emblem(you(), &EMBLEM),
        ])),
    ])
    .card()
    .creating(&[&DOG_ILLUSION, &EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MORDENKAINEN: &str = Card::Mordenkainen;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a hand becomes the library and the library becomes the hand")
            .permanents(
                P0,
                &[Permanent::new(MORDENKAINEN).counters(CounterKind::Loyalty, 10)],
            )
            .hand(P0, &[Prop::Vanilla, Prop::Flier])
            .library(P0, &[Card::Island, Card::Swamp, Card::Forest])
            .actions(&[
                ME.activates(MORDENKAINEN, 2),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has_cards(Zone::Library, 2),
                ME.has(Zone::Library, Prop::Flier, 1),
            ]),
        Scenario::new("an empty hand is exchanged too")
            .permanents(
                P0,
                &[Permanent::new(MORDENKAINEN).counters(CounterKind::Loyalty, 10)],
            )
            .library(P0, &[Card::Island, Card::Swamp])
            .actions(&[
                ME.activates(MORDENKAINEN, 2),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.has_cards(Zone::Library, 0),
            ]),
    ];
}
