// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasured Find {B}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand. Exile Treasured Find.
// End of the generated card header.
// Provisional (unread 199abbf89994, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreasuredFind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[return_to_hand(target()), exile(this())]))])
    .card();
