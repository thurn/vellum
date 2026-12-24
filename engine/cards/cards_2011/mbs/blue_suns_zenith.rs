// Generated from the card store by `just card header`: notes go below the end marker.
//! Blue Sun's Zenith {X}{U}{U}{U}
//! Instant
//!
//! Target player draws X cards. Shuffle Blue Sun's Zenith into its owner's library.
// End of the generated card header.
// Provisional (unread d19ec4ea87f6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlueSunsZenith
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Draw {
                player: target_player(),
                count: Amount::X,
            },
            shuffle_into(Players::OwnerOf(this()), this()),
        ]))])
    .card();
