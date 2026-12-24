// Generated from the card store by `just card header`: notes go below the end marker.
//! Captivating Vampire {1}{B}{B}
//! Creature — Vampire, 2/2
//!
//! Other Vampire creatures you control get +1/+1.
//! Tap five untapped Vampires you control: Gain control of target creature. It becomes a Vampire in
//! addition to its other types.
// End of the generated card header.
// Phase draft 42d8396f97e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::CaptivatingVampire
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Vampire),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(5),
            },
        )]))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::Indefinite),
            modify(
                target(),
                &[Modification::AddSubtype(Subtype::Vampire)],
                Duration::Indefinite,
            ),
        ])),
    ])
    .card();
