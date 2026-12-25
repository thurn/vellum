// Generated from the card store by `just card header`: notes go below the end marker.
//! Nim Shambler {2}{B}{B}
//! Creature — Zombie, 2/1
//!
//! This creature gets +1/+0 for each artifact you control.
//! Sacrifice a creature: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 5b015ddfab55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimShambler
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card();
