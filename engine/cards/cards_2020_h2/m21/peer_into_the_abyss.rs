// Generated from the card store by `just card header`: notes go below the end marker.
//! Peer into the Abyss {4}{B}{B}{B}
//! Sorcery
//!
//! Target player draws cards equal to half the number of cards in their library and loses half
//! their life. Round up each time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::PeerIntoTheAbyss
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Draw {
                player: target_player(),
                count: Amount::Half {
                    of: &Amount::Count(&library_of(&target_player())),
                    round_up: true,
                },
            },
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Half {
                    of: &Amount::Life(target_player()),
                    round_up: true,
                },
            },
        ]))])
    .card();
