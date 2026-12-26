// Generated from the card store by `just card header`: notes go below the end marker.
//! Honor the God-Pharaoh {2}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard a card.
//! Draw two cards. Amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a
//! Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ZOMBIE_ARMY, ZOMBIES};

pub static CARD: CardDef = Printed::HonorTheGodPharaoh
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), amass(ZOMBIES, 1)]))])
    .card()
    .creating(&[&ZOMBIE_ARMY]);
