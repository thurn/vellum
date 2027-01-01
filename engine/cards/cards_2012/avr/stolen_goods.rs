// Generated from the card store by `just card header`: notes go below the end marker.
//! Stolen Goods {3}{U}
//! Sorcery
//!
//! Target opponent exiles cards from the top of their library until they exile a nonland card.
//! Until end of turn, you may cast that card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StolenGoods
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::ExileUntil {
            player: target_player(),
            matching: ExileMatch::Card {
                filter: Filter::Not(&Filter::Types(Types::LAND)),
                below: None,
            },
            when_found: &permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN.free()),
        })])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Stolen Goods casts the back face of a modal double-faced card")
                .interaction(&[Card::KolvoriGodOfKinship])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .hand(P0, &[Card::StolenGoods])
                .library(P0, &[Card::Island; 20])
                .library(
                    P1,
                    &[
                        Card::KolvoriGodOfKinship,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    Action::cast(P0, Card::StolenGoods),
                    Action::pass(P0),
                    Action::cast(P0, Card::KolvoriGodOfKinship),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                ]),
        ];
}
