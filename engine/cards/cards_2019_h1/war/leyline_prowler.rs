// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline Prowler {1}{B}{G}
//! Creature — Nightmare Beast, 2/3
//!
//! Deathtouch, lifelink
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 350c9bc791ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeylineProwler
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
