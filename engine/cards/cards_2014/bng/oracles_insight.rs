// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle's Insight {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: Scry 1, then draw a card." (To scry 1, look at the top card of your
//! library, then you may put that card on the bottom.)
// End of the generated card header.
// Phase draft a3110cbfcc92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OraclesInsight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP).effect(&sequence(&[scry(you(), 1), draw(you(), 1)]))])
    .card();
