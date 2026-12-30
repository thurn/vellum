// Generated from the card store by `just card header`: notes go below the end marker.
//! Localized Destruction {3}{W}{W}
//! Sorcery
//!
//! You get {E} (an energy counter), then you may pay one or more {E}. If you do, each creature you
//! control with power equal to the amount of {E} paid this way gains indestructible until end of
//! turn.
//! Destroy all creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LocalizedDestruction
    .abilities(&[Ability::spell().effect(&sequence(&[
        add_player_counters(you(), CounterKind::Energy, 1),
        may_pay_positive_counters(you(), CounterKind::Energy),
        if_then(
            if_you_do(),
            &modify(
                permanents(Filter::All(&[
                    creature(),
                    yours(),
                    Filter::stat(
                        Stat::Power,
                        Comparison::Equal,
                        StatValue::Amount(&Amount::Paid(PaidAmount::CountersPaid)),
                    ),
                ])),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ),
        destroy(permanents(creature())),
    ]))])
    .card();
