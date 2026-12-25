// Generated from the card store by `just card header`: notes go below the end marker.
//! Churning Eddy {3}{U}
//! Sorcery
//!
//! Return target creature and target land to their owners' hands.
// End of the generated card header.
// Provisional (unread 3217356e5266, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChurningEddy
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&return_to_hand(Objects::And(&target(), &nth_target(1))))])
    .card();
