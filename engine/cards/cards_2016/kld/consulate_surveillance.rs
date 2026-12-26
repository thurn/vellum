// Generated from the card store by `just card header`: notes go below the end marker.
//! Consulate Surveillance {3}{W}
//! Enchantment
//!
//! When this enchantment enters, you get {E}{E}{E}{E} (four energy counters).
//! Pay {E}{E}: Prevent all damage that would be dealt to you this turn by a source of your choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsulateSurveillance
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 4)),
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[CostPart::PayCounters(CounterKind::Energy, 2)],
        ))
        .effect(&prevent_all_from_chosen_source(Recipients::Players(you()))),
    ])
    .card();
