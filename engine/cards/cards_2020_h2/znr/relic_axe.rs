// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Axe {2}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +1/+1. If it's a Warrior, it gets +2/+1 instead.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ON_A_WARRIOR: Condition =
    Condition::Is(Objects::AttachedTo, Filter::Subtype(Subtype::Warrior));

pub static CARD: CardDef = Printed::RelicAxe
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&ON_A_WARRIOR)),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(ON_A_WARRIOR),
            modifications: &[Modification::ModifyPt(2, 1)],
        })
        .in_paragraph_before(),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
