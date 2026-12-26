// Generated from the card store by `just card header`: notes go below the end marker.
//! Simian Sling {R}
//! Artifact Creature — Equipment Monkey, 1/1
//!
//! Equipped creature gets +1/+1.
//! Whenever this creature or equipped creature becomes blocked, it deals 1 damage to defending
//! player.
//! Reconfigure {2} ({2}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EQUIPPED_BLOCKED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    Subject::AttachedTo,
);
static BLOCKED: Trigger = Trigger::BECOMES_BLOCKED.also(&EQUIPPED_BLOCKED);

pub static CARD: CardDef = Printed::SimianSling
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&BLOCKED).effect(&damage_from(
            Objects::TriggeredOn,
            &Recipients::Players(Players::DefendingPlayer),
            Amount::Fixed(1),
        )),
        Ability::reconfigure_attach(mana("{2}")),
        Ability::reconfigure_unattach(mana("{2}")),
    ])
    .card();
