// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakshasa Gravecaller {4}{B}
//! Creature — Demon, 3/6
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, create two 2/2 black Zombie creature tokens.
// End of the generated card header.
// Provisional (unread d3e69fa87df0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rakshasa Gravecaller
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::RakshasaGravecaller
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&create_tokens(you(), &ZOMBIE, 2)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
