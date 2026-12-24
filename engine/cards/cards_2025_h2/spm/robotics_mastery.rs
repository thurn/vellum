// Generated from the card store by `just card header`: notes go below the end marker.
//! Robotics Mastery {4}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, create two 1/1 colorless Robot artifact creature tokens with flying.
//! Enchanted creature gets +2/+2.
// End of the generated card header.
// Provisional (unread 46d8a4d7b973, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Robotics Mastery
static ROBOT: CardDef = Token::RobotTokenC11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RoboticsMastery
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&create_tokens(you(), &ROBOT, 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card()
    .creating(&[&ROBOT]);
