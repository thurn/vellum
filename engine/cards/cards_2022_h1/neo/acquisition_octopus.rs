// Generated from the card store by `just card header`: notes go below the end marker.
//! Acquisition Octopus {2}{U}
//! Artifact Creature — Equipment Octopus, 2/2
//!
//! Whenever this creature or equipped creature deals combat damage to a player, draw a card.
//! Reconfigure {2} ({2}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "This creature or equipped creature deals combat damage to a player".
static EQUIPPED_HITS: Trigger =
    Trigger::deals_damage(Subject::AttachedTo, Dealing::Combat, DealtTo::Player);
static HITS: Trigger = Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.also(&EQUIPPED_HITS);

pub static CARD: CardDef = Printed::AcquisitionOctopus
    .abilities(&[
        Ability::triggered(&HITS).effect(&draw(you(), 1)),
        Ability::reconfigure_attach(mana("{2}")),
        Ability::reconfigure_unattach(mana("{2}")),
    ])
    .card();
