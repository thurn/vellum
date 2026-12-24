// Generated from the card store by `just card header`: notes go below the end marker.
//! Rainveil Rejuvenator {3}{G}
//! Creature — Elephant Druid, 2/4
//!
//! When this creature enters, you may mill three cards. (You may put the top three cards of your
//! library into your graveyard.)
//! {T}: Add an amount of {G} equal to this creature's power.
// End of the generated card header.
// Provisional (unread ced84000077e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainveilRejuvenator
    .abilities(&[
        when_enters(&may(you(), &mill(you(), 3))),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Green,
                Amount::Power(Objects::This),
            )],
        ),
    ])
    .card();
