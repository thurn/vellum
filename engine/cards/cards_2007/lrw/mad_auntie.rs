// Generated from the card store by `just card header`: notes go below the end marker.
//! Mad Auntie {2}{B}
//! Creature — Goblin Shaman, 2/2
//!
//! Other Goblin creatures you control get +1/+1.
//! {T}: Regenerate another target Goblin.
// End of the generated card header.
// Phase draft 3b2af932267b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MadAuntie
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Goblin),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::TAP)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Subtype(Subtype::Goblin)).other(),
            )
            .effect(&regenerate(target())),
    ])
    .card();
