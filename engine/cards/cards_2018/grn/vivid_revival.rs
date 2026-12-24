// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivid Revival {4}{G}
//! Sorcery
//!
//! Return up to three target multicolored cards from your graveyard to your hand. Exile Vivid
//! Revival.
// End of the generated card header.
// Provisional (unread b2a22ec68d4c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VividRevival
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Whose(&Players::You), Filter::Multicolored]),
        ))
        .effect(&sequence(&[return_to_hand(target()), exile(this())]))])
    .card();
