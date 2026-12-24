// Generated from the card store by `just card header`: notes go below the end marker.
//! Disturbed Burial {1}{B}
//! Sorcery
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 5e5496b8a884, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisturbedBurial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
