// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Jab {R}
//! Sorcery
//!
//! Flame Jab deals 1 damage to any target.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (unread c7082131dba4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameJab
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .casting(&[CastingOption::Retrace])
    .card();
