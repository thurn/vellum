// Generated from the card store by `just card header`: notes go below the end marker.
//! Brass Knuckles {4}
//! Artifact — Equipment
//!
//! When you cast this spell, copy it. (The copy becomes a token.)
//! Equipped creature has double strike as long as two or more Equipment are attached to it.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrassKnuckles
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&copy_spell_keeping_targets(this())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&Objects::AttachedTo),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
