// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline Prowler {1}{B}{G}
//! Creature — Nightmare Beast, 2/3
//!
//! Deathtouch, lifelink
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 350c9bc791ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeylineProwler
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
