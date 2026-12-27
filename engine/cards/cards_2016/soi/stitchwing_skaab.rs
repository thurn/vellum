// Generated from the card store by `just card header`: notes go below the end marker.
//! Stitchwing Skaab {3}{U}
//! Creature — Zombie Horror, 3/1
//!
//! Flying
//! {1}{U}, Discard two cards: Return this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StitchwingSkaab
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{U}"),
        &[CostPart::Chosen(
            vellum_card::CostAction::Discard,
            vellum_card::Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: vellum_card::Measure::Count(2),
            },
        )],
    ))
    .in_graveyard()
    .effect(&put_onto_battlefield(&vellum_card::PutOnto {
        objects: Objects::This,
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
