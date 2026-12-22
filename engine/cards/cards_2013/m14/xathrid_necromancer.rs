// Generated from the card store by `just card header`: notes go below the end marker.
//! Xathrid Necromancer {2}{B}
//! Creature — Human Wizard, 2/2
//!
//! Whenever this creature or another Human creature you control dies, create a tapped 2/2 black
//! Zombie creature token.
// End of the generated card header.
// Phase draft 0aa4630170e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Xathrid Necromancer
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::XathridNecromancer
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tapped_tokens(you(), &ZOMBIE, 1))])
    .card()
    .creating(&[&ZOMBIE]);
