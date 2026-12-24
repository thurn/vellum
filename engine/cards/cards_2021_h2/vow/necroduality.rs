// Generated from the card store by `just card header`: notes go below the end marker.
//! Necroduality {3}{U}
//! Enchantment
//!
//! Whenever a nontoken Zombie you control enters, create a token that's a copy of that creature.
// End of the generated card header.
// Phase draft c5efd43f1add: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::Necroduality
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_copy(you(), that_card()))])
    .card();
