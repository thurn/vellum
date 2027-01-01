// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Rays {2}{R}
//! Sorcery
//!
//! Choose a color. Searing Rays deals damage to each player equal to the number of creatures of
//! that color that player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingRays
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::Color),
        Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[(
                Recipients::Players(each_player()),
                Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::All(&[creature(), Filter::Chosen(ChosenKind::Color)]),
                )),
            )],
        }),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
