// Generated from the card store by `just card header`: notes go below the end marker.
//! Crumbling Vestige
//! Land
//!
//! This land enters tapped.
//! When this land enters, add one mana of any color.
//! {T}: Add {C}. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread 0ff879d4da01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrumblingVestige
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&add_mana_of_one_color(you(), Amount::Fixed(1))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
