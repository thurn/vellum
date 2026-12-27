// Generated from the card store by `just card header`: notes go below the end marker.
//! Marang River Skeleton {1}{B}
//! Creature — Skeleton, 1/1
//!
//! {B}: Regenerate this creature.
//! Megamorph {3}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread a4f97bca70ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarangRiverSkeleton
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{3}{B}")))])
    .card();
