// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Honor Guard {2}{W}
//! Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! {U}{U}: This creature phases out. (While it's phased out, it's treated as though it doesn't
//! exist. It phases in before you untap during your next untap step.)
// End of the generated card header.
// Phase draft 1a79d21832e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisHonorGuard
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}{U}"))).effect(&phase_out(this())),
        Ability::flanking(),
    ])
    .card();
