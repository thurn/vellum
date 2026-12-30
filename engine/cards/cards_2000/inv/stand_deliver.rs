// Generated from the card store by `just card header`: notes go below the end marker.
//! Stand {W}
//! Instant
//!
//! Prevent the next 2 damage that would be dealt to target creature this turn.
//!
//! Deliver {2}{U}
//! Instant
//!
//! Return target permanent to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::StandDeliver,
    PrintedShape::Stand,
    &[
        Printed::Stand.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&prevent_next_damage(Recipients::Permanents(target()), 2))]),
        Printed::Deliver.abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target()))]),
    ],
);
