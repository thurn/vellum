// Generated from the card store by `just card header`: notes go below the end marker.
//! Tragic Poet {W}
//! Creature — Human, 1/1
//!
//! {T}, Sacrifice this creature: Return target enchantment card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 6381e7b75a70, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TragicPoet
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
