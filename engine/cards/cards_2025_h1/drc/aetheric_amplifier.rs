// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetheric Amplifier {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {4}, {T}: Choose one. Activate only as a sorcery.
//! • Double the number of each kind of counter on target permanent.
//! • Double the number of each kind of counter you have.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AethericAmplifier
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated_modal(
            Cost::of(mana("{4}"), &[CostPart::TAP]),
            &Modal::choose_one(&[
                Mode::new(
                    &double_each_kind_of_counter(target()),
                    &[TargetSpec::permanent(Filter::Any)],
                ),
                Mode::new(&double_each_kind_of_player_counter(you()), &[]),
            ]),
        )
        .as_a_sorcery(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
