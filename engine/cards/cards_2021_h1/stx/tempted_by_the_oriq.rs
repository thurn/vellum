// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempted by the Oriq {1}{U}{U}{U}
//! Sorcery
//!
//! For each opponent, gain control of up to one target creature or planeswalker that player
//! controls with mana value 3 or less.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemptedByTheOriq
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
                    Filter::All(&[Filter::Types(Types::PLANESWALKER), mana_value_at_most(3)]),
                ]),
            )
            .for_each_opponent(),
        )
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
