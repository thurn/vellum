// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Bomb {1}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, you may flip a coin. If you win the flip, put a fuse counter on
//! this enchantment. If you lose the flip, remove a fuse counter from this enchantment.
//! Remove five fuse counters from this enchantment and sacrifice it: It deals 20 damage to target
//! player or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBomb
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &sequence(&[
                flip_coin(you()),
                if_else(
                    if_you_win_the_flip(),
                    &add_counters(this(), CounterKind::Fuse, 1),
                    &remove_counters(this(), CounterKind::Fuse, 1),
                ),
            ]),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::remove_n(CounterKind::Fuse, 5),
            CostPart::SACRIFICE,
        ]))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(20)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::Name)]),
        Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();
