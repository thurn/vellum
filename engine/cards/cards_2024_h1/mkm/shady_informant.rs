// Generated from the card store by `just card header`: notes go below the end marker.
//! Shady Informant {3}{B}{R}
//! Creature — Ogre Rogue, 4/2
//!
//! When this creature dies, it deals 2 damage to any target.
//! Disguise {2}{B/R}{B/R} (You may cast this card face down for {3} as a 2/2 creature with ward
//! {2}. Turn it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadyInformant
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{2}{B/R}{B/R}")))])
    .card();
