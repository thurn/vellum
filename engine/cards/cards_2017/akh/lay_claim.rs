// Generated from the card store by `just card header`: notes go below the end marker.
//! Lay Claim {5}{U}{U}
//! Enchantment — Aura
//!
//! Enchant permanent
//! You control enchanted permanent.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft f5fde25af862: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LayClaim
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
