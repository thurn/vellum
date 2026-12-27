// Generated from the card store by `just card header`: notes go below the end marker.
//! Advanced Stitchwing {3}{U}{U}
//! Creature — Zombie Horror, 3/4
//!
//! Flying
//! {2}{U}, Discard two cards: Return this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdvancedStitchwing
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{U}"),
        &[CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(2),
            },
        )],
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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
