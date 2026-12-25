// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexgold Slith {1}{W}
//! Creature — Slith, 2/1
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever this creature attacks, you may pay {E}{E}. If you do, it gains first strike until end
//! of turn.
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexgoldSlith
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 2)],
                ),
            ),
            if_then(
                if_you_do(),
                &modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
