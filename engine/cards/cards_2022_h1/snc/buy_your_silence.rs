// Generated from the card store by `just card header`: notes go below the end marker.
//! Buy Your Silence {4}{W}
//! Sorcery
//!
//! Exile target nonland permanent. Its controller creates a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 4cd948c80e18, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::BuyYourSilence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(controller_of(nth_target(0)), &TREASURE, 1),
        ]))])
    .card()
    .creating(&[&TREASURE]);
