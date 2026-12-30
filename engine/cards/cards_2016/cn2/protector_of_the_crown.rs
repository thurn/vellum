// Generated from the card store by `just card header`: notes go below the end marker.
//! Protector of the Crown {5}{W}
//! Creature — Giant Soldier, 2/5
//!
//! When this creature enters, you become the monarch.
//! All damage that would be dealt to you is dealt to this creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProtectorOfTheCrown
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::replacing(&Replacement::redirects_damage(
            Players::You,
            Objects::This,
        )),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
