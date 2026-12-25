// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions of Phyrexia {2}{R}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, exile the top card of your library. You may play that card this
//! turn.
//! At the beginning of your end step, if you didn't play a card from exile this turn, create a
//! tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast
//! a nonartifact spell.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::VisionsOfPhyrexia
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Not(&Condition::PlayedFromExile(Players::You)))
            .effect(&create_tapped_tokens(you(), &POWERSTONE, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card()
    .creating(&[&POWERSTONE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Visions of Phyrexia creates a tapped Powerstone token when no card was played from exile",
        )
        .battlefield(P0, &[Card::VisionsOfPhyrexia])
        .library(P0, &[Card::Mountain, Card::Island])
        .library(P1, &[Card::Island, Card::Island, Card::Island])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Exile, Card::Mountain, 1),
            ME.controls("Powerstone Token", 1),
            advance_to(3, TurnStep::End),
            Resolve,
            ME.controls("Powerstone Token", 2),
        ]),
        Scenario::new(
            "Visions of Phyrexia does not trigger when you played a land from exile this turn",
        )
        .battlefield(P0, &[Card::VisionsOfPhyrexia])
        .library(P0, &[Card::Mountain, Card::Island])
        .library(P1, &[Card::Island, Card::Island, Card::Island])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.controls("Powerstone Token", 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(Card::Mountain),
            ME.controls(Card::Mountain, 1),
            advance_to(3, TurnStep::End),
            ME.controls("Powerstone Token", 1),
        ]),
        Scenario::new("Visions of Phyrexia counts a land played from exile as an effect resolves")
            .interaction(&[Card::ShelldockIsle])
            .battlefield(P0, &[Card::VisionsOfPhyrexia, Card::Island])
            .hand(P0, &[Card::ShelldockIsle])
            .library(
                P0,
                &[
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P1, &[Card::Plains; 22])
            .actions(&[
                ME.plays(Card::ShelldockIsle),
                Resolve,
                ME.picks(Card::Island),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.controls("Powerstone Token", 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(Card::ShelldockIsle, 3),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::Island),
                ME.controls(Card::Island, 2),
                advance_to(3, TurnStep::End),
                ME.controls("Powerstone Token", 1),
            ]),
    ];
}
