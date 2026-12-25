// Generated from the card store by `just card header`: notes go below the end marker.
//! Glassblower's Puzzleknot {2}
//! Artifact
//!
//! When this artifact enters, scry 2, then you get {E}{E}. (You get two energy counters. To scry 2,
//! look at the top two cards of your library, then put any number of them on the bottom and the
//! rest on top in any order.)
//! {2}{U}, Sacrifice this artifact: Scry 2, then you get {E}{E}.
// End of the generated card header.
// Provisional (unread 1a6c9a7a88e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlassblowersPuzzleknot
    .abilities(&[
        when_enters(&sequence(&[
            scry(you(), 2),
            add_player_counters(you(), CounterKind::Energy, 2),
        ])),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            scry(you(), 2),
            add_player_counters(you(), CounterKind::Energy, 2),
        ])),
    ])
    .wordings(&[
        Wording::of(0).says_you_at(&[1]).joined(&[Join::Then]),
        Wording::of(1).says_you_at(&[1]).joined(&[Join::Then]),
    ])
    .card();
