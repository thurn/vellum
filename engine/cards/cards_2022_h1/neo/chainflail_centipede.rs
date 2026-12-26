// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainflail Centipede {2}{B}
//! Artifact Creature — Equipment Insect, 2/2
//!
//! Whenever this creature or equipped creature attacks, it gets +2/+0 until end of turn.
//! Reconfigure {2} ({2}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EQUIPPED_ATTACKS: Trigger =
    Trigger::of(vellum_card::TriggerEvent::Attacks, Subject::AttachedTo);
static ATTACKS: Trigger = Trigger::ATTACKS.also(&EQUIPPED_ATTACKS);

pub static CARD: CardDef = Printed::ChainflailCentipede
    .abilities(&[
        Ability::triggered(&ATTACKS).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::reconfigure_attach(mana("{2}")),
        Ability::reconfigure_unattach(mana("{2}")),
    ])
    .card();
