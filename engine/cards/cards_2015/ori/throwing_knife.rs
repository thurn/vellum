// Generated from the card store by `just card header`: notes go below the end marker.
//! Throwing Knife {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Whenever equipped creature attacks, you may sacrifice this Equipment. If you do, this Equipment
//! deals 2 damage to any target.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 30b1f60ed36b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrowingKnife
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &deal_damage_to_any_target(2)),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();
