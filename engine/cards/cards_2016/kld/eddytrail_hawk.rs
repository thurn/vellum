// Generated from the card store by `just card header`: notes go below the end marker.
//! Eddytrail Hawk {1}{W}
//! Creature — Bird, 1/2
//!
//! Flying
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever this creature attacks, you may pay {E}. If you do, another target attacking creature
//! gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 18f981eae5bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EddytrailHawk
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                )
                .other(),
            )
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
                        &[Modification::AddKeywords(Keywords::FLYING)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
