// Generated from the card store by `just card header`: notes go below the end marker.
//! Revive {1}{G}
//! Sorcery
//!
//! Return target green card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 82cff49020d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Revive
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Whose(&Players::You), Filter::Colors(Colors::GREEN)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
