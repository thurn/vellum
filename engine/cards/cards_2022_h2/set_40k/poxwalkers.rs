// Generated from the card store by `just card header`: notes go below the end marker.
//! Poxwalkers {2}{B}
//! Creature — Zombie, 3/1
//!
//! Deathtouch
//! Curse of the Walking Pox — Whenever you cast a spell from anywhere other than your hand, return
//! this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (unread 480beb64cd08, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Poxwalkers
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_outside_hand(Players::You, Filter::Any) },
    )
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
    }))])
    .flavor_words(&[FlavorWord::new(0, "Curse of the Walking Pox")])
    .card();
