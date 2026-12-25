// Generated from the card store by `just card header`: notes go below the end marker.
//! Splitting Slime {3}{G}{G}
//! Creature — Ooze, 3/3
//!
//! {4}{G}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
//! When this creature becomes monstrous, create a token that's a copy of this creature. (The token
//! has no counters and isn't monstrous.)
// End of the generated card header.
// Provisional (unread 5e437f070396, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplittingSlime
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{G}{G}"))).effect(&monstrosity(3)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS).effect(&create_copy(you(), this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
