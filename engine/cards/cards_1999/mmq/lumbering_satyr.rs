// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumbering Satyr {2}{G}{G}
//! Creature — Satyr Beast, 5/4
//!
//! All creatures have forestwalk. (They can't be blocked as long as defending player controls a
//! Forest.)
// End of the generated card header.
// Provisional (unread 275453ab84ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LumberingSatyr
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FORESTWALK)],
    })])
    .card();
