// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumbering Satyr {2}{G}{G}
//! Creature — Satyr Beast, 5/4
//!
//! All creatures have forestwalk. (They can't be blocked as long as defending player controls a
//! Forest.)
// End of the generated card header.
// Phase draft 275453ab84ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LumberingSatyr
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FORESTWALK)],
    })])
    .card();
