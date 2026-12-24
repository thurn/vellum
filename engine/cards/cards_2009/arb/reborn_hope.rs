// Generated from the card store by `just card header`: notes go below the end marker.
//! Reborn Hope {G}{W}
//! Sorcery
//!
//! Return target multicolored card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread b6d5f06777f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RebornHope
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Whose(&Players::You), Filter::Multicolored]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
