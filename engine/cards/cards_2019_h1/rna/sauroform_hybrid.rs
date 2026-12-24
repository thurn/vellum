// Generated from the card store by `just card header`: notes go below the end marker.
//! Sauroform Hybrid {1}{G}
//! Creature — Human Lizard Warrior, 2/2
//!
//! {4}{G}{G}: Adapt 4. (If this creature has no +1/+1 counters on it, put four +1/+1 counters on
//! it.)
// End of the generated card header.
// Provisional (unread 1f83697b7333, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SauroformHybrid
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{G}{G}"))).effect(&Effect::Adapt(4))])
    .card();
