// Generated from the card store by `just card header`: notes go below the end marker.
//! Mad Auntie {2}{B}
//! Creature — Goblin Shaman, 2/2
//!
//! Other Goblin creatures you control get +1/+1.
//! {T}: Regenerate another target Goblin.
// End of the generated card header.
// Provisional (unread 3b2af932267b, rulings, ui): `just set debt` says what is left to settle.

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
