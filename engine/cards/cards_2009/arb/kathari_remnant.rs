// Generated from the card store by `just card header`: notes go below the end marker.
//! Kathari Remnant {2}{U}{B}
//! Creature — Bird Skeleton, 0/1
//!
//! Flying
//! {B}: Regenerate this creature.
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Provisional (unread 687ab3f770bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KathariRemnant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
        Ability::cascade(),
    ])
    .card();
