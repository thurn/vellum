// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull Prophet {B}{G}
//! Creature — Human Druid, 3/1
//!
//! {T}: Add {B} or {G}.
//! {T}: Mill two cards. (Put the top two cards of your library into your graveyard.)
// End of the generated card header.
// Phase draft 692bccfca7d2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
