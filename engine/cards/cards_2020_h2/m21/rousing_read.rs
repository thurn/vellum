// Generated from the card store by `just card header`: notes go below the end marker.
//! Rousing Read {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw two cards, then discard a card.
//! Enchanted creature gets +1/+1 and has flying.
// End of the generated card header.
// Phase draft ee039da2866e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RousingRead
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[draw(you(), 2), discard(you(), 1)])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
