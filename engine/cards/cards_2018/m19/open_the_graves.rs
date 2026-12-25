// Generated from the card store by `just card header`: notes go below the end marker.
//! Open the Graves {3}{B}{B}
//! Enchantment
//!
//! Whenever a nontoken creature you control dies, create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread f9738d04b83c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Open the Graves
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::OpenTheGraves
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &ZOMBIE, 1))])
    .card()
    .creating(&[&ZOMBIE]);
