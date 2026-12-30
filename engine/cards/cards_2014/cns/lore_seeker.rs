// Generated from the card store by `just card header`: notes go below the end marker.
//! Lore Seeker {2}
//! Artifact Creature — Construct, 2/2
//!
//! Reveal this card as you draft it. After you draft this card, you may add a booster pack to the
//! draft. (Your next pick is from that booster pack. Pass it to the next player and it's drafted
//! this draft round.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoreSeeker
    .abilities(&[Ability::drafting(&Drafting::AddBoosterPack)])
    .card();
