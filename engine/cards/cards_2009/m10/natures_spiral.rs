// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Spiral {1}{G}
//! Sorcery
//!
//! Return target permanent card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 280827120cd4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesSpiral
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
