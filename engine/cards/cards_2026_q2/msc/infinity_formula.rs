// Generated from the card store by `just card header`: notes go below the end marker.
//! Infinity Formula {2}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +1/+2 and has "Whenever this creature attacks, you gain 2 life."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread de2a059e7053, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfinityFormula
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[whenever_attacks(&gain_life(you(), 2))])
    .card();
