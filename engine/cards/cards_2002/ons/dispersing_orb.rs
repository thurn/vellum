// Generated from the card store by `just card header`: notes go below the end marker.
//! Dispersing Orb {3}{U}{U}
//! Enchantment
//!
//! {3}{U}, Sacrifice a permanent: Return target permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 9a96661fd164, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DispersingOrb
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{U}"),
        &[CostPart::sacrifice(Filter::Any)],
    ))
    .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
    .effect(&return_to_hand(target()))])
    .card();
