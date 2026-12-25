// Generated from the card store by `just card header`: notes go below the end marker.
//! Spontaneous Artist {3}{R}
//! Creature — Human Rogue, 3/3
//!
//! When this creature enters, you get {E} (an energy counter).
//! Pay {E}: Target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread f37941c5bfbe, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpontaneousArtist
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            1,
        )]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
