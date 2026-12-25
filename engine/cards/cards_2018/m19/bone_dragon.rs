// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Dragon {3}{B}{B}
//! Creature — Dragon Skeleton, 5/4
//!
//! Flying
//! {3}{B}{B}, Exile seven other cards from your graveyard: Return this card from your graveyard to
//! the battlefield tapped.
// End of the generated card header.
// Provisional (unread f46c5490ab5a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::BoneDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{B}{B}"),
        &[CostPart::exile_other(7, Zone::Graveyard, Filter::Any)],
    ))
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
    .card();
