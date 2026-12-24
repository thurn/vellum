// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonmail Hauberk {4}
//! Artifact — Equipment
//!
//! Equipped creature gets +4/+2.
//! Equip—Sacrifice a creature.
// End of the generated card header.
// Provisional (unread 89d2b937fff5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonmailHauberk
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 2)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .as_a_sorcery()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&attach(this(), target())),
    ])
    .card();
