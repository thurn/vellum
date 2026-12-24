// Generated from the card store by `just card header`: notes go below the end marker.
//! Dryad's Revival {2}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand.
//! Flashback {4}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread e27fbcc29a77, rulings, ui): `just set debt` says what is left to settle.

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
