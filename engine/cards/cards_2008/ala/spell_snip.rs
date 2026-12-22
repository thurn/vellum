// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Snip {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft f49427804424: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellSnip
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{1}"))),
        Ability::cycling(mana("{2}")),
    ])
    .card();
