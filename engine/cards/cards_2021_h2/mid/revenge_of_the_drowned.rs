// Generated from the card store by `just card header`: notes go below the end marker.
//! Revenge of the Drowned {3}{U}
//! Instant
//!
//! Target creature's owner puts it on their choice of the top or bottom of their library. You
//! create a 2/2 black Zombie creature token with decayed. (It can't block. When it attacks,
//! sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

pub static CARD: CardDef = Printed::RevengeOfTheDrowned
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::TopOrBottom),
            create_tokens(you(), &ZOMBIE_DECAYED, 1),
        ]))])
    .wordings(&[Wording::of(0).says_you().refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);
