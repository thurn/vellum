// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaius van Baelsar {2}{B}{B}
//! Legendary Creature — Human Soldier, 3/2
//!
//! When Gaius van Baelsar enters, choose one —
//! • Each player sacrifices a creature token of their choice.
//! • Each player sacrifices a nontoken creature of their choice.
//! • Each player sacrifices an enchantment of their choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaiusVanBaelsar
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &sacrifice_chosen(each_player(), Filter::All(&[creature(), Filter::Token]), 1),
                &[],
            ),
            Mode::new(
                &sacrifice_chosen(each_player(), Filter::All(&[creature(), nontoken()]), 1),
                &[],
            ),
            Mode::new(
                &sacrifice_chosen(each_player(), Filter::Types(Types::ENCHANTMENT), 1),
                &[],
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
