// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidings of War {R}
//! Sorcery
//!
//! Amass Goblins 1. If this spell was cast from a graveyard, amass Goblins 3 instead. (To amass
//! Goblins X, put X +1/+1 counters on an Army you control. It's also a Goblin. If you don't control
//! an Army, create a 0/0 black Goblin Army creature token first.)
//! Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread c588afa28607, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidingsOfWar
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::CastFrom(Objects::This, Zone::Graveyard),
        &amass(crate::tokens::GOBLINS, 3),
        &amass(crate::tokens::GOBLINS, 1),
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);
