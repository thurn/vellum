// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Rift {3}{R}
//! Sorcery
//!
//! Destroy target land.
//! Flashback {5}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 0a89497147ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthRift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}{R}"),
        parts: &[],
    }])
    .card();
