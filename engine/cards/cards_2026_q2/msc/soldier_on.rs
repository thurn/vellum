// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldier On {2}{W}
//! Instant
//!
//! Put two +1/+1 counters on target creature. Untap it.
// End of the generated card header.
// Provisional (unread 7a1029a55173, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldierOn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            Effect::Untap(target()),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
