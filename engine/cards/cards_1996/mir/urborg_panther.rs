// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Panther {2}{B}
//! Creature — Nightstalker Cat, 2/2
//!
//! {B}, Sacrifice this creature: Destroy target creature blocking it.
//! Sacrifice a creature named Feral Shadow, a creature named Breathstealer, and this creature:
//! Search your library for a card named Spirit of the Night, put that card onto the battlefield,
//! then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgPanther
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ])))
            .effect(&destroy(target())),
        Ability::activated(Cost::of_parts(&[
            CostPart::sacrifice_one_of_each(&[
                Filter::All(&[creature(), Filter::Named("Feral Shadow")]),
                Filter::All(&[creature(), Filter::Named("Breathstealer")]),
            ]),
            CostPart::SACRIFICE,
        ]))
        .effect(&search(
            you(),
            Filter::Named("Spirit of the Night"),
            Found::OntoBattlefield,
        )),
    ])
    .card();
