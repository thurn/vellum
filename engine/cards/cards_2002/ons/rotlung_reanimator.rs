// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotlung Reanimator {2}{B}
//! Creature — Zombie Cleric, 2/2
//!
//! Whenever this creature or another Cleric dies, create a 2/2 black Zombie creature token.
// End of the generated card header.
// Phase draft 344d04fd5c9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Rotlung Reanimator
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::RotlungReanimator
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::ThisOr(Filter::Subtype(Subtype::Cleric)),
            )
        },
    )
    .effect(&create_tokens(you(), &ZOMBIE, 1))])
    .card()
    .creating(&[&ZOMBIE]);
