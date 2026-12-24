// Generated from the card store by `just card header`: notes go below the end marker.
//! Peer Past the Veil {2}{R}{G}
//! Instant
//!
//! Discard your hand. Then draw X cards, where X is the number of card types among cards in your
//! graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeerPastTheVeil
    .abilities(&[Ability::spell()
        .where_x()
        .joined(&[vellum_card::Join::StopThen])
        .effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Draw {
                player: you(),
                count: Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            },
        ]))])
    .card();
