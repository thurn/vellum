// Generated from the card store by `just card header`: notes go below the end marker.
//! Iconic Shield {W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+2 and has "Whenever this creature attacks, another target attacking
//! creature gains indestructible until end of turn." (Damage and effects that say "destroy" don't
//! destroy it.)
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 2f4a0f55ef76, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IconicShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2), Modification::grant(0)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))])
    .card();
