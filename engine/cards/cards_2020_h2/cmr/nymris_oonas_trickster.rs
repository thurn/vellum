// Generated from the card store by `just card header`: notes go below the end marker.
//! Nymris, Oona's Trickster {3}{U}{B}
//! Legendary Creature — Faerie Knight, 1/6
//!
//! Flash
//! Flying
//! Whenever you cast your first spell during each opponent's turn, look at the top two cards of
//! your library. Put one of those cards into your hand and the other into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NymrisOonasTrickster
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .triggers_while(&Condition::TurnOf(Players::EachOpponent))
    .effect(&dig_choose(
        you(),
        2,
        &Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
            different: None,
        },
        LibraryRest::Graveyard,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The first spell on the second opponent's turn digs")
                .seats(3)
                .at(3, P2, TurnStep::PrecombatMain)
                .hand(P0, &[Prop::FlashCreature])
                .battlefield(
                    P0,
                    &[
                        Card::NymrisOonasTrickster,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .library(P0, &[Card::Plains, Card::Island])
                .actions(&[
                    ME.casts(Prop::FlashCreature),
                    Resolve,
                    ME.picks(Card::Island),
                    Resolve,
                    ME.has_cards(Zone::Hand, 1),
                    ME.has_cards(Zone::Graveyard, 1),
                ]),
        ];
}
