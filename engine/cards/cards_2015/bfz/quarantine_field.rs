// Generated from the card store by `just card header`: notes go below the end marker.
//! Quarantine Field {X}{X}{W}{W}
//! Enchantment
//!
//! This enchantment enters with X isolation counters on it.
//! When this enchantment enters, for each isolation counter on it, exile up to one target nonland
//! permanent an opponent controls until this enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of targets is the number of counters it has as its ability is put on the stack
/// (its ruling), and not X: Doubling Season doubles both.
pub static CARD: CardDef = Printed::QuarantineField
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Isolation,
            &Amount::X,
        )),
        Ability::triggered(&const { Trigger::enters_counting(CounterKind::Isolation) })
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                Filter::All(&[nonland(), Filter::Whose(&Players::EachOpponent)]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
