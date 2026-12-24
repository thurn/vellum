// Generated from the card store by `just card header`: notes go below the end marker.
//! Alloy Myr {3}
//! Artifact Creature — Myr, 2/2
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 110f8edc7872, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlloyMyr
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
