// Generated from the card store by `just card header`: notes go below the end marker.
//! Flood {U}
//! Enchantment
//!
//! {U}{U}: Tap target creature without flying.
// End of the generated card header.
// Provisional (unread 1b8e58a42cbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flood
    .abilities(&[Ability::activated(Cost::mana(mana("{U}{U}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
