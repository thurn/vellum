// Generated from the card store by `just card header`: notes go below the end marker.
//! Regrowth {1}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 4db781d8c4ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Regrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&return_to_hand(target()))])
    .card();
