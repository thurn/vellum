// Generated from the card store by `just card header`: notes go below the end marker.
//! Hex Magic {2}{R}
//! Sorcery — Arcane
//!
//! Exile all the cards from your hand, then draw that many cards. Until the end of your next turn,
//! you may play cards exiled this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexMagic
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(hand_of(&Players::You)),
        Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
        permit_cast(
            you(),
            Objects::ExiledThisWay,
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .card();
