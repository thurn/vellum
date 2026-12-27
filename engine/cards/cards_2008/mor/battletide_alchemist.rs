// Generated from the card store by `just card header`: notes go below the end marker.
//! Battletide Alchemist {3}{W}{W}
//! Creature — Kithkin Cleric, 3/4
//!
//! If a source would deal damage to a player, you may prevent X of that damage, where X is the
//! number of Clerics you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_A_PLAYER: DamageMatch = DamageMatch {
    to: Some(Recipients::Players(Players::EachPlayer)),
    ..DamageMatch::ANY
};
pub static CARD: CardDef = Printed::BattletideAlchemist
    .abilities(&[Ability::replacing(
        &Replacement::may_prevent_counted_damage(
            &TO_A_PLAYER,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Cleric),
                yours(),
            ]))),
        ),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
