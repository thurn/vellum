// Generated from the card store by `just card header`: notes go below the end marker.
//! Saruman the White {4}{U}
//! Legendary Creature — Avatar Wizard, 4/4
//!
//! Ward {2}
//! Whenever you cast your second spell each turn, amass Orcs 2. (Put two +1/+1 counters on an Army
//! you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army
//! creature token first.)
// End of the generated card header.
// Provisional (unread 4c0b1f4ffb7e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarumanTheWhite
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&amass(crate::tokens::ORCS, 2)),
    ])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
