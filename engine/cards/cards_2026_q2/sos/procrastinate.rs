// Generated from the card store by `just card header`: notes go below the end marker.
//! Procrastinate {X}{U}
//! Sorcery
//!
//! Tap target creature. Put twice X stun counters on it. (If a permanent with a stun counter would
//! become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (unread 967e69562c54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Procrastinate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            Effect::AddCounters {
                objects: target(),
                kind: CounterKind::Stun,
                count: Amount::Times(2, &Amount::X),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
