// Generated from the card store by `just card header`: notes go below the end marker.
//! Snap {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand. Untap up to two lands.
// End of the generated card header.
// Provisional (unread ae38d92e32c2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Snap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            untap_up_to(you(), 2, permanents(Filter::Types(Types::LAND))),
        ]))])
    .card();
