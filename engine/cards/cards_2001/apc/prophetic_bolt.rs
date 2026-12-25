// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophetic Bolt {3}{U}{R}
//! Instant
//!
//! Prophetic Bolt deals 4 damage to any target. Look at the top four cards of your library. Put one
//! of those cards into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread e86cc0c16568, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PropheticBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            dig(you(), 4, taken_into_hand(1), LibraryOrder::Any),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
