// Generated from the card store by `just card header`: notes go below the end marker.
//! Return to Battle {B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 48c5389c5562, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnToBattle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
