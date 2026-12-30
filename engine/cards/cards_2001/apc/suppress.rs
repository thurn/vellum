// Generated from the card store by `just card header`: notes go below the end marker.
//! Suppress {2}{B}
//! Sorcery
//!
//! Target player exiles all cards from their hand face down. At the beginning of the end step of
//! that player's next turn, that player returns those cards to their hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Suppress
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::Keyword(&KeywordEffect::FaceDown(
                    FaceDownEffect::ExileFaceDownLinked(hand_of(&target_player())),
                )),
                delay_in_their_next_turn(1, target_player()),
            ])),
        Ability::triggered(&Trigger::during_their_next_turn(TurnStep::End))
            .effect(&return_to_hand(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The hand returns at the end step of that player's next turn")
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
                .hand(P0, &[Card::Suppress])
                .hand(P1, &[Card::GrizzlyBears])
                .actions(&[
                    ME.casts(Card::Suppress),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.has(Zone::Exile, Card::GrizzlyBears, 1),
                    advance_to(2, TurnStep::End),
                    Resolve,
                    THEM.has(Zone::Hand, Card::GrizzlyBears, 1),
                ]),
        ];
}
