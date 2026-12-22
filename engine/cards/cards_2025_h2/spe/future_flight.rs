// Generated from the card store by `just card header`: notes go below the end marker.
//! Future Flight {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw two cards.
//! Enchanted creature gets +2/+0 and has flying. (It can't be blocked except by creatures with
//! flying or reach.)
// End of the generated card header.
// Phase draft 3878eb30f62b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FutureFlight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
