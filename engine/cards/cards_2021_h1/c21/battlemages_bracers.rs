// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlemage's Bracers {2}{R}
//! Artifact — Equipment
//!
//! Equipped creature has haste.
//! Whenever an ability of equipped creature is activated, if it isn't a mana ability, you may pay
//! {1}. If you do, copy that ability. You may choose new targets for the copy.
//! Equip {2}
// End of the generated card header.

use crate::prelude::*;

/// "An ability of equipped creature is activated, if it isn't a mana ability."
const EQUIPPED_ACTIVATES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Acts(Acts::of(vellum_card::Act::ActivatesAbility)),
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::BattlemagesBracers
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&EQUIPPED_ACTIVATES).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop, Join::Stop])])
    .card();
