// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasured Find {B}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand. Exile Treasured Find.
// End of the generated card header.
// Phase draft 199abbf89994: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreasuredFind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[return_to_hand(target()), exile(this())]))])
    .card();
