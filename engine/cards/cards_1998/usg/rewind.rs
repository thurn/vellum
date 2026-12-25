// Generated from the card store by `just card header`: notes go below the end marker.
//! Rewind {2}{U}{U}
//! Instant
//!
//! Counter target spell. Untap up to four lands.
// End of the generated card header.
// Provisional (unread 45db920b01b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rewind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            untap_up_to(you(), 4, permanents(Filter::Types(Types::LAND))),
        ]))])
    .card();
