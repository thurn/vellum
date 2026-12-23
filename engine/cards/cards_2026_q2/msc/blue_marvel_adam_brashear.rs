// Generated from the card store by `just card header`: notes go below the end marker.
//! Blue Marvel, Adam Brashear {3}{U}{U}
//! Legendary Creature — Human Scientist Hero, 3/5
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Whenever you draw your second card each turn, put a +1/+1 counter on Blue Marvel.
// End of the generated card header.
// Phase draft 871cbb0788ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::BlueMarvelAdamBrashear
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::ward(Cost::mana(mana("{2}"))),
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
