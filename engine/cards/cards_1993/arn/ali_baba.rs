// Generated from the card store by `just card header`: notes go below the end marker.
//! Ali Baba {R}
//! Creature — Human Rogue, 1/1
//!
//! {R}: Tap target Wall.
// End of the generated card header.
// Provisional (unread 41501ea552e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AliBaba
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Wall),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
