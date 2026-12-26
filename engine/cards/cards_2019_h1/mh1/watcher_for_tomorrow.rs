// Generated from the card store by `just card header`: notes go below the end marker.
//! Watcher for Tomorrow {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! Hideaway 4 (When this creature enters, look at the top four cards of your library, exile one
//! face down, then put the rest on the bottom in a random order.)
//! This creature enters tapped.
//! When this creature leaves the battlefield, put the exiled card into its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatcherForTomorrow
    .abilities(&[
        Ability::hideaway(4),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_hand(exiled_with_this())),
    ])
    .card();
