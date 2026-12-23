// Generated from the card store by `just card header`: notes go below the end marker.
//! Close Encounter {1}{G}
//! Instant
//!
//! As an additional cost to cast this spell, choose a creature you control or a warped creature
//! card you own in exile.
//! Close Encounter deals damage equal to the power of the chosen creature or card to target
//! creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature you control or a warped creature card you own in exile".
const CHOICE: Objects = Objects::And(
    &permanents(creature_you_control()),
    &Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[
            Filter::Warped,
            Filter::Types(Types::CREATURE),
            Filter::Owned(&Players::You),
        ]),
    },
);

pub static CARD: CardDef = Printed::CloseEncounter
    .additional_cost(&[CostPart::choose(&CHOICE)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Power(Objects::Paid(CostAction::Choose)),
        })])
    .card();
