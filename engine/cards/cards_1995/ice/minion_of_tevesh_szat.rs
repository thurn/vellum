// Generated from the card store by `just card header`: notes go below the end marker.
//! Minion of Tevesh Szat {4}{B}{B}{B}
//! Creature — Demon Minion, 4/4
//!
//! At the beginning of your upkeep, this creature deals 2 damage to you unless you pay {B}{B}.
//! {T}: Target creature gets +3/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 4f3255f02ab4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MinionOfTeveshSzat
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                &unless_pays(&deal_damage_to(you(), 2), you(), mana("{B}{B}")),
            ),
            Ability::activated(Cost::TAP)
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[Modification::ModifyPt(3, -2)],
                    Duration::EndOfTurn,
                )),
        ])
        .card();
