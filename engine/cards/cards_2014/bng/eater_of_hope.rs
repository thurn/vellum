// Generated from the card store by `just card header`: notes go below the end marker.
//! Eater of Hope {5}{B}{B}
//! Creature — Demon, 6/4
//!
//! Flying
//! {B}, Sacrifice another creature: Regenerate this creature.
//! {2}{B}, Sacrifice two other creatures: Destroy target creature.
// End of the generated card header.
// Provisional (unread d93d460ce5c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::EaterOfHope
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&regenerate(this())),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                    other: true,
                    measure: Measure::Count(2),
                },
            )],
        ))
        .target(&TargetSpec::creature())
        .effect(&destroy(target())),
    ])
    .card();
