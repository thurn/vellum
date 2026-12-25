// Generated from the card store by `just card header`: notes go below the end marker.
//! Teacher's Pest {B}{G}
//! Creature — Skeleton Pest, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever this creature attacks, you gain 1 life.
//! {B}{G}: Return this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (unread 5f4a20103cfd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::TeachersPest
    .keywords(Keywords::MENACE)
    .abilities(&[
        whenever_attacks(&gain_life(you(), 1)),
        Ability::activated(Cost::mana(mana("{B}{G}")))
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
