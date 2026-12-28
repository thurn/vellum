// Generated from the card store by `just card header`: notes go below the end marker.
//! Kumano, Master Yamabushi {3}{R}{R}
//! Legendary Creature — Human Shaman, 4/4
//!
//! {1}{R}: Kumano deals 1 damage to any target.
//! If a creature dealt damage by Kumano this turn would die, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature this creature dealt damage to this turn.
const BURNED: Filter = Filter::All(&[creature(), Filter::DealtDamageByThisThisTurn]);

pub static CARD: CardDef = Printed::KumanoMasterYamabushi
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}")))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::replacing(&Replacement::dies_to(&BURNED, Zone::Exile)),
    ])
    .card();
