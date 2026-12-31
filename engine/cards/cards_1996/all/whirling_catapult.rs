// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirling Catapult {4}
//! Artifact
//!
//! {2}, Exile the top two cards of your library: This artifact deals 1 damage to each creature with
//! flying and each player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlingCatapult
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::ExileTop(2)])).effect(
            &Effect::DealDamage {
                to: Recipients::Both(
                    each_player(),
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::FLYING),
                    ])),
                ),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
