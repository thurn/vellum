// Generated from the card store by `just card header`: notes go below the end marker.
//! Reconstruction {U}
//! Sorcery
//!
//! Return target artifact card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 54ddd8326968, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reconstruction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
