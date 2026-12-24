// Generated from the card store by `just card header`: notes go below the end marker.
//! Covenant of Blood {6}{B}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Covenant of Blood deals 4 damage to any target and you gain 4 life.
// End of the generated card header.
// Provisional (unread 18043678cc04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CovenantOfBlood
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            gain_life(you(), 4),
        ]))])
    .card();
