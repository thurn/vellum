// Generated from the card store by `just card header`: notes go below the end marker.
//! Smelted Chargebug {1}{R}
//! Artifact Creature — Insect, 1/3
//!
//! Menace
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever this creature attacks, you may pay {E}. If you do, another target attacking creature
//! gets +1/+0 and gains menace until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmeltedChargebug
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::permanent(Filter::All(&[creature(), Filter::Attacking])).other())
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
                            Modification::AddKeywords(Keywords::MENACE),
                        ],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
