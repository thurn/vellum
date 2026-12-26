// Generated from the card store by `just card header`: notes go below the end marker.
//! Tormentor's Helm {R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Whenever equipped creature becomes blocked, it deals 1 damage to defending player.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EQUIPPED_BLOCKED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::TormentorsHelm
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&EQUIPPED_BLOCKED).effect(&damage_from(
            Objects::TriggeredOn,
            &Recipients::Players(Players::DefendingPlayer),
            Amount::Fixed(1),
        )),
        Ability::equip(mana("{1}")),
    ])
    .card();
