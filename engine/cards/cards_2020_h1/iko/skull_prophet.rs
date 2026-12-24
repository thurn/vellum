// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull Prophet {B}{G}
//! Creature — Human Druid, 3/1
//!
//! {T}: Add {B} or {G}.
//! {T}: Mill two cards. (Put the top two cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (unread 692bccfca7d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullProphet
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::activated(Cost::TAP).effect(&mill(you(), 2)),
    ])
    .card();
