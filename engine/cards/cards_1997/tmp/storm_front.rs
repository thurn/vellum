// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Front {G}
//! Enchantment
//!
//! {G}{G}: Tap target creature with flying.
// End of the generated card header.
// Provisional (unread 7f6071c382e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormFront
    .abilities(&[Ability::activated(Cost::mana(mana("{G}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
