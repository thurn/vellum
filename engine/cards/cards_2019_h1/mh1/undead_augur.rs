// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Augur {B}{B}
//! Creature — Zombie Wizard, 2/2
//!
//! Whenever this creature or another Zombie you control dies, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (unread 6aba61c6f0c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UndeadAugur
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))
    ])
    .card();
