// Generated from the card store by `just card header`: notes go below the end marker.
//! Yawgmoth Demon {4}{B}{B}
//! Creature — Phyrexian Demon, 6/6
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! First strike (This creature deals combat damage before creatures without first strike.)
//! At the beginning of your upkeep, you may sacrifice an artifact. If you don't, tap this creature
//! and it deals 2 damage to you.
// End of the generated card header.
// Provisional (unread 257a2c542ed5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YawgmothDemon
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
            ),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[Effect::Tap(this()), deal_damage_to(you(), 2)]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
