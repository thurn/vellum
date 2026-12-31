// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Embermage {3}{R}
//! Creature — Human Wizard, 2/2
//!
//! {1}{R}: This creature deals 1 damage to any target and 1 damage to itself.
// End of the generated card header.
// Provisional (unread 11453c1d71a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessEmbermage
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target_and_itself::<1, 1>())])
    .card();
