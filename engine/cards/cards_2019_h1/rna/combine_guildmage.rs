// Generated from the card store by `just card header`: notes go below the end marker.
//! Combine Guildmage {G}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! {1}{G}, {T}: This turn, each creature you control enters with an additional +1/+1 counter on it.
//! {1}{U}, {T}: Move a +1/+1 counter from target creature you control onto another target creature
//! you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MINE: Filter = creature_you_control();
static ONE_MORE: Replacement =
    Replacement::others_enter_with_counters(&MINE, CounterKind::PlusOne, &Amount::Fixed(1));

pub static CARD: CardDef = Printed::CombineGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
            .effect(&replace_until(&ONE_MORE, Duration::EndOfTurn)),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(creature_you_control()).distinct(),
            ])
            .effect(&move_counter(CounterKind::PlusOne, target(), nth_target(1))),
    ])
    .card();
