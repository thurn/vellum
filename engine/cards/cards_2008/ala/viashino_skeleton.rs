// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Skeleton {3}{R}
//! Creature — Lizard Skeleton, 2/1
//!
//! {1}{B}, Discard a card: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 6f72e7c389da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoSkeleton
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::discard(Filter::Any)]))
            .effect(&regenerate(this())),
    ])
    .card();
