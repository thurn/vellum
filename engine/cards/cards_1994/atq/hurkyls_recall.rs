// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurkyl's Recall {1}{U}
//! Instant
//!
//! Return all artifacts target player owns to their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HurkylsRecall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Owned(&target_player()),
        ]))))])
    .card();
