// Generated from the card store by `just card header`: notes go below the end marker.
//! Argivian Find {W}
//! Instant
//!
//! Return target artifact or enchantment card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread fcbd753a9062, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgivianFind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
