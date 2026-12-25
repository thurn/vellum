// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Trashmaster {2}{R}{R}
//! Creature — Goblin Warrior, 3/3
//!
//! Other Goblins you control get +1/+1.
//! Sacrifice a Goblin: Destroy target artifact.
// End of the generated card header.
// Provisional (unread 6a4b18eddd98, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinTrashmaster
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Goblin),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Goblin,
        ))]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target())),
    ])
    .card();
