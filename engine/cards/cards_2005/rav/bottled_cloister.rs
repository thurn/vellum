// Generated from the card store by `just card header`: notes go below the end marker.
//! Bottled Cloister {4}
//! Artifact
//!
//! At the beginning of each opponent's upkeep, exile all cards from your hand face down.
//! At the beginning of your upkeep, return all cards you own exiled with this artifact to your
//! hand, then draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BottledCloister
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinked(hand_of(&Players::You)),
            )),
        ),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            return_to_hand(Objects::Matching(
                &Objects::ExiledWithThis,
                Filter::Owned(&Players::You),
            )),
            draw(you(), 1),
        ])),
    ])
    .card();
