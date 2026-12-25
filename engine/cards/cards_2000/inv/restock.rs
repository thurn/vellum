// Generated from the card store by `just card header`: notes go below the end marker.
//! Restock {3}{G}{G}
//! Sorcery
//!
//! Return two target cards from your graveyard to your hand. Exile Restock.
// End of the generated card header.
// Provisional (unread 75bd2d4612da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Restock
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[return_to_hand(target()), exile(this())]))])
    .card();
