// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle's Insight {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: Scry 1, then draw a card." (To scry 1, look at the top card of your
//! library, then you may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread a3110cbfcc92, rulings, ui): `just set debt` says what is left to settle.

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
