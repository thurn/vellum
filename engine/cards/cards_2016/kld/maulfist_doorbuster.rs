// Generated from the card store by `just card header`: notes go below the end marker.
//! Maulfist Doorbuster {3}{R}
//! Creature — Human Warrior, 4/2
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever this creature attacks, you may pay {E}. If you do, target creature can't block this
//! turn.
// End of the generated card header.
// Provisional (unread ab8ae714977a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaulfistDoorbuster
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::creature())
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
                    &change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::Block(target()),
                            when: When::Never,
                        },
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
