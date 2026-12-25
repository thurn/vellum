// Generated from the card store by `just card header`: notes go below the end marker.
//! Feast of Sanity {3}{B}
//! Enchantment
//!
//! Whenever you discard a card, this enchantment deals 1 damage to any target and you gain 1 life.
// End of the generated card header.
// Provisional (unread 91cdb990af2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeastOfSanity
    .abilities(&[Ability::triggered(&Trigger::discards(Players::You))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            gain_life(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
