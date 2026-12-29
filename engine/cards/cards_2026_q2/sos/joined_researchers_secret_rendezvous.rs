// Generated from the card store by `just card header`: notes go below the end marker.
//! Joined Researchers {1}{W}
//! Creature — Human Cleric Wizard, 2/2
//!
//! First strike
//! At the beginning of each end step, if an opponent has more cards in hand than you, this creature
//! becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares
//! it.)
//!
//! Secret Rendezvous {1}{W}{W}
//! Sorcery
//!
//! You and target opponent each draw three cards.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::JoinedResearchersSecretRendezvous,
    PrintedShape::JoinedResearchers,
    &[
        Printed::JoinedResearchers
            .keywords(Keywords::FIRST_STRIKE)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
                    .only_if(&Condition::Compare(
                        Amount::Most(
                            Players::EachOpponent,
                            &Amount::Count(&hand_of(&Players::You)),
                        ),
                        Comparison::MoreThan,
                        Amount::Count(&hand_of(&Players::You)),
                    ))
                    .effect(&PREPARE),
            ]),
        Printed::SecretRendezvous.abilities(&[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[draw(you(), 3), draw(target_player(), 3)]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Secret Rendezvous draws three for each of the two players")
                .battlefield(
                    P0,
                    &[
                        Card::JoinedResearchersSecretRendezvous,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P1, &[Card::Island; 2])
                .library(P0, &[Card::Plains; 6])
                .library(P1, &[Card::Island; 6])
                .actions(&[
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Exile, "Secret Rendezvous", 1),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.casts_face("Secret Rendezvous", FaceIx::BACK),
                    Resolve,
                    ME.has_cards(Zone::Hand, 4),
                ]),
        ];
}
