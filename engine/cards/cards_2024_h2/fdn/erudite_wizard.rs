// Generated from the card store by `just card header`: notes go below the end marker.
//! Erudite Wizard {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 038025f71f12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::EruditeWizard
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
