// Generated from the card store by `just card header`: notes go below the end marker.
//! Ratchet Bomb {2}
//! Artifact
//!
//! {T}: Put a charge counter on this artifact.
//! {T}, Sacrifice this artifact: Destroy each nonland permanent with mana value equal to the number
//! of charge counters on this artifact.
// End of the generated card header.
// Provisional (unread 045acaab7bde, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RatchetBomb
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(tap_and_sacrifice()).effect(&destroy(permanents(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Charge)),
            ),
        ])))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
