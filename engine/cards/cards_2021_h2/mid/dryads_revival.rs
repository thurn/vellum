// Generated from the card store by `just card header`: notes go below the end marker.
//! Dryad's Revival {2}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand.
//! Flashback {4}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft e27fbcc29a77: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DryadsRevival
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{G}"),
        parts: &[],
    }])
    .card();
