// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravewaker {4}{B}{B}
//! Creature — Bird Spirit, 5/5
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! {5}{B}{B}: Return target creature card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (unread 53805e2372f9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::Gravewaker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{B}{B}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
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
