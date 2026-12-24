// Generated from the card store by `just card header`: notes go below the end marker.
//! Princess Lucrezia {3}{U}{U}{B}
//! Legendary Creature — Human Wizard, 5/4
//!
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (unread 82e036a96404, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrincessLucrezia
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])
    .card();
