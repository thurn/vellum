// Generated from the card store by `just card header`: notes go below the end marker.
//! Pit Trap {2}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Destroy target attacking creature without flying. It can't be
//! regenerated.
// End of the generated card header.
// Provisional (unread 7cefef0160cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitTrap
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]),
            ))
            .effect(&destroy_without_regeneration(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
