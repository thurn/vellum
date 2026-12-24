// Generated from the card store by `just card header`: notes go below the end marker.
//! Monstrous Emergence {1}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, choose a creature you control or reveal a creature
//! card from your hand.
//! Monstrous Emergence deals damage equal to the power of the creature you chose or the card you
//! revealed to target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature you control or ... a creature card from your hand".
const CHOICE: Objects = Objects::And(
    &permanents(creature_you_control()),
    &Objects::All {
        zone: Zone::Hand,
        filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    },
);

pub static CARD: CardDef = Printed::MonstrousEmergence
    .additional_cost(&[CostPart::choose(&CHOICE)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Power(Objects::Paid(CostAction::Choose)),
        })])
    .card();
