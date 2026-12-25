// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Trailblazer {R}{G}
//! Creature — Elemental, 2/2
//!
//! Other Elementals you control get +1/+0.
//! {2}{R}{G}: This creature gets +1/+1 until end of turn for each Elemental you control.
// End of the generated card header.
// Provisional (unread 4694610216c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreepingTrailblazer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elemental),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::activated(Cost::mana(mana("{2}{R}{G}"))).effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elemental),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elemental),
                    Filter::Whose(&Players::You),
                ]))),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
