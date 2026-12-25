// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodweaver's Puzzleknot {2}
//! Artifact
//!
//! When this artifact enters, you gain 3 life and get {E}{E}{E} (three energy counters).
//! {2}{G}, Sacrifice this artifact: You gain 3 life and get {E}{E}{E}.
// End of the generated card header.
// Provisional (unread 0507588746c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodweaversPuzzleknot
    .abilities(&[
        when_enters(&sequence(&[
            gain_life(you(), 3),
            add_player_counters(you(), CounterKind::Energy, 3),
        ])),
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            gain_life(you(), 3),
            add_player_counters(you(), CounterKind::Energy, 3),
        ])),
    ])
    .card();
