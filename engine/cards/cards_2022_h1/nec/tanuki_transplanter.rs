// Generated from the card store by `just card header`: notes go below the end marker.
//! Tanuki Transplanter {3}{G}
//! Artifact Creature — Equipment Dog, 2/4
//!
//! Whenever this creature or equipped creature attacks, add an amount of {G} equal to its power.
//! Until end of turn, you don't lose this mana as steps and phases end.
//! Reconfigure {3} ({3}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EQUIPPED_ATTACKS: Trigger =
    Trigger::of(vellum_card::TriggerEvent::Attacks, Subject::AttachedTo);
static ATTACKS: Trigger = Trigger::ATTACKS.also(&EQUIPPED_ATTACKS);

pub static CARD: CardDef = Printed::TanukiTransplanter
    .abilities(&[
        Ability::triggered(&ATTACKS).effect(&Effect::Mana(ManaGain::Kept {
            player: Players::You,
            color: ManaColor::Green,
            amount: Amount::Power(Objects::TriggeredOn),
            until: Duration::EndOfTurn,
        })),
        Ability::reconfigure_attach(mana("{3}")),
        Ability::reconfigure_unattach(mana("{3}")),
    ])
    .card();
