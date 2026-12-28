// Generated from the card store by `just card header`: notes go below the end marker.
//! Doran, Besieged by Time {1}{W}{B}{G}
//! Legendary Creature — Treefolk Druid, 0/5
//!
//! Each creature spell you cast with toughness greater than its power costs {1} less to cast.
//! Whenever a creature you control attacks or blocks, it gets +X/+X until end of turn, where X is
//! the difference between its power and toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const YOURS_BLOCKS: Trigger = Trigger::of(
    TriggerEvent::Blocks { what: None },
    Subject::A(creature_you_control()),
);
const YOURS_ATTACKS_OR_BLOCKS: Trigger =
    Trigger::of(TriggerEvent::Attacks, Subject::A(creature_you_control())).also(&YOURS_BLOCKS);

/// "The difference between its power and toughness", found once as the ability resolves.
static DIFFERENCE: Amount = Amount::AbsoluteDifference(
    &Amount::Power(Objects::TriggeredOn),
    &Amount::Toughness(Objects::TriggeredOn),
);

pub static CARD: CardDef = Printed::DoranBesiegedByTime
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::All(&[
                creature(),
                Filter::stat(Stat::Toughness, Comparison::MoreThan, StatValue::OwnPower),
            ]),
            SpellCost::Less(1),
        )),
        Ability::triggered(&YOURS_ATTACKS_OR_BLOCKS).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::plus_pt_by(&DIFFERENCE, &DIFFERENCE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
