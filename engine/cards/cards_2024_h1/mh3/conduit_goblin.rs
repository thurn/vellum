// Generated from the card store by `just card header`: notes go below the end marker.
//! Conduit Goblin {R}{W}
//! Creature — Goblin Warrior, 2/2
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! At the beginning of combat on your turn, you may pay {E}. If you do, another target creature you
//! control gets +1/+0 and gains haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConduitGoblin
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(creature_you_control()).other())
            .effect(&sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        ManaCost::NONE,
                        &[CostPart::PayCounters(CounterKind::Energy, 1)],
                    ),
                ),
                if_then(
                    if_you_do(),
                    &modify(
                        target(),
                        &[
                            Modification::ModifyPt(1, 0),
                            Modification::AddKeywords(Keywords::HASTE),
                        ],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
