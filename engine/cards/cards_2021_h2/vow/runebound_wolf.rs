// Generated from the card store by `just card header`: notes go below the end marker.
//! Runebound Wolf {1}{R}
//! Creature — Wolf, 2/2
//!
//! {3}{R}, {T}: This creature deals damage equal to the number of Wolves and Werewolves you control
//! to target opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneboundWolf
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Wolf),
                        Filter::Subtype(Subtype::Werewolf),
                    ]),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
