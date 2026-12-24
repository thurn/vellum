// Generated from the card store by `just card header`: notes go below the end marker.
//! Desecrated Earth {4}{B}
//! Sorcery
//!
//! Destroy target land. Its controller discards a card.
// End of the generated card header.
// Provisional (unread 15fd18c7ad9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesecratedEarth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            discard(controller_of(target()), 1),
        ]))])
    .card();
