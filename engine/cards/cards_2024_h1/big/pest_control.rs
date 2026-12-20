// Generated from the card store by `just card header`: notes go below the end marker.
//! Pest Control {W}{B}
//! Sorcery
//!
//! Destroy all nonland permanents with mana value 1 or less.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 4381d026a095: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestControl
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            mana_value_at_most(1),
        ])))),
        Ability::cycling(mana("{2}")),
    ])
    .card();
