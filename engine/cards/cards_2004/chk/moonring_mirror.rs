// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonring Mirror {5}
//! Artifact
//!
//! Whenever you draw a card, exile the top card of your library face down.
//! At the beginning of your upkeep, you may exile all cards from your hand face down. If you do,
//! put all other cards you own exiled with this artifact into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonringMirror
    .abilities(&[
        Ability::triggered(&Trigger::draws(Players::You)).effect(&Effect::Keyword(
            &KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownLinked(top_of_library(
                &you(),
                1,
            ))),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &sequence(&[
                Effect::Keyword(&KeywordEffect::FaceDown(
                    FaceDownEffect::ExileFaceDownLinked(hand_of(&Players::You)),
                )),
                return_to_hand(matching(
                    &exiled_with_this(),
                    Filter::All(&[
                        Filter::Owned(&Players::You),
                        Filter::Not(&Filter::OneOf(&those())),
                    ]),
                )),
            ]),
        )),
    ])
    .card();
