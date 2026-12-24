// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoulish Procession {1}{B}
//! Enchantment
//!
//! Whenever one or more nontoken creatures die, create a 2/2 black Zombie creature token with
//! decayed. This ability triggers only once each turn. (A creature with decayed can't block. When
//! it attacks, sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (unread e353a588bcdc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::GhoulishProcession
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&create_tokens(you(), &ZOMBIE_DECAYED, 1))])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);
