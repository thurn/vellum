// Generated from the card store by `just card header`: notes go below the end marker.
//! Rainveil Rejuvenator {3}{G}
//! Creature — Elephant Druid, 2/4
//!
//! When this creature enters, you may mill three cards. (You may put the top three cards of your
//! library into your graveyard.)
//! {T}: Add an amount of {G} equal to this creature's power.
// End of the generated card header.
// Phase draft ced84000077e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
