// Generated from the card store by `just card header`: notes go below the end marker.
//! Rottenmouth Viper {5}{B}
//! Creature — Elemental Snake, 6/6
//!
//! As an additional cost to cast this spell, you may sacrifice any number of nonland permanents.
//! This spell costs {1} less to cast for each permanent sacrificed this way.
//! Whenever this creature enters or attacks, put a blight counter on it. Then for each blight
//! counter on it, each opponent loses 4 life unless that player sacrifices a nonland permanent of
//! their choice or discards a card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);
static BLIGHT: Amount = Amount::Counters(Objects::This, CounterKind::Blight);
static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(nonland())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];

pub static CARD: CardDef = Printed::RottenmouthViper
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS).effect(&sequence(&[
        add_counters(this(), CounterKind::Blight, 1),
        Effect::LoseLifeUnlessEach {
            players: each_opponent(),
            times: &BLIGHT,
            life: 4,
            cost: Cost::of_parts(&EITHER_PART),
        },
    ]))])
    .casting(&[CastingOption::ReducingSacrifice {
        filter: nonland(),
        less: 1,
    }])
    .card();
