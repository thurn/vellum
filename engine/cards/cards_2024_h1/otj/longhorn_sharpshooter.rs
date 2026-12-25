// Generated from the card store by `just card header`: notes go below the end marker.
//! Longhorn Sharpshooter {2}{R}
//! Creature — Minotaur Rogue, 3/3
//!
//! Reach
//! When this card becomes plotted, it deals 2 damage to any target.
//! Plot {3}{R} (You may pay {3}{R} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LonghornSharpshooter
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_PLOTTED)
            .in_zones(ZoneSet::of(Zone::Exile))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::plot(mana("{3}{R}")),
    ])
    .card();
