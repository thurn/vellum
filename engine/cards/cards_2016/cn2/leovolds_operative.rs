// Generated from the card store by `just card header`: notes go below the end marker.
//! Leovold's Operative {2}{G}
//! Creature — Elf Rogue, 3/2
//!
//! Draft this card face up.
//! As you draft a card, you may draft an additional card from that booster pack. If you do, turn
//! this card face down, then pass the next booster pack without drafting a card from it. (You may
//! look at that booster pack.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeovoldsOperative
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::ExtraPickThenSkipPack),
    ])
    .card();
