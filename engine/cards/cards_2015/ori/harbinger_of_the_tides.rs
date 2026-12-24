// Generated from the card store by `just card header`: notes go below the end marker.
//! Harbinger of the Tides {U}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! You may cast this spell as though it had flash if you pay {2} more to cast it. (You may cast it
//! any time you could cast an instant.)
//! When this creature enters, you may return target tapped creature an opponent controls to its
//! owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarbingerOfTheTides
    .casting(&[CastingOption::AdditionalForFlash {
        cost: mana("{2}"),
        parts: &[],
    }])
    .abilities(
        &[
            when_enters(&may(you(), &return_to_hand(target()))).target(&TargetSpec::permanent(
                Filter::All(&[
                    creature(),
                    Filter::Tapped,
                    Filter::Whose(&Players::EachOpponent),
                ]),
            )),
        ],
    )
    .card();
