// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Bauble {0}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Look at a card at random in target player's hand. You draw a card
//! at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasBauble
    .abilities(&[
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::ChooseAtRandom(hand_of(&target_player())),
                look_at(you(), those()),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
