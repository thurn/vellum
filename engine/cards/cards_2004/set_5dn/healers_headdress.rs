// Generated from the card store by `just card header`: notes go below the end marker.
//! Healer's Headdress {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+2 and has "{T}: Prevent the next 1 damage that would be dealt to any
//! target this turn."
//! {W}{W}: Attach this Equipment to target creature you control.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread b74466bdbf65, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HealersHeaddress
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2), Modification::grant(0)],
        }),
        Ability::activated(Cost::mana(mana("{W}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))])
    .card();
