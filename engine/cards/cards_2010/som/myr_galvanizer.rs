// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Galvanizer {3}
//! Artifact Creature — Myr, 2/2
//!
//! Other Myr creatures you control get +1/+1.
//! {1}, {T}: Untap each other Myr you control.
// End of the generated card header.
// Provisional (unread cf3bc36f2cc3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrGalvanizer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Myr),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&Effect::Untap(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Myr),
                Filter::Whose(&Players::You),
            ]))),
        )),
    ])
    .card();
