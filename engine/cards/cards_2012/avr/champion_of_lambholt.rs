// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of Lambholt {1}{G}{G}
//! Creature — Human Warrior, 1/1
//!
//! Creatures with power less than this creature's power can't block creatures you control.
//! Whenever another creature you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ChampionOfLambholt
    .abilities(&[
        Ability::rule_change(
            &const {
                blocked_by(
                    permanents(creature_you_control()),
                    BlockedBy::SourceLesserPower,
                )
            },
        ),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Enters,
                    Subject::Another(creature_you_control()),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
