// Generated from the card store by `just card header`: notes go below the end marker.
//! Widespread Brutality {1}{B}{R}{R}
//! Sorcery
//!
//! Amass Zombies 2, then the Army you amassed deals damage equal to its power to each non-Army
//! creature. (To amass Zombies 2, put two +1/+1 counters on an Army you control. It's also a
//! Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ZOMBIE_ARMY, ZOMBIES};

pub static CARD: CardDef = Printed::WidespreadBrutality
    .abilities(&[Ability::spell().effect(&sequence(&[
        amass(ZOMBIES, 2),
        damage_from(
            those(),
            &Recipients::Permanents(permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Army)),
            ]))),
            Amount::Power(those()),
        ),
    ]))])
    .card()
    .creating(&[&ZOMBIE_ARMY]);
