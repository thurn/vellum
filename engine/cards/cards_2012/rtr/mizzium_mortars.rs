// Generated from the card store by `just card header`: notes go below the end marker.
//! Mizzium Mortars {1}{R}
//! Sorcery
//!
//! Mizzium Mortars deals 4 damage to target creature you don't control.
//! Overload {3}{R}{R}{R} (You may cast this spell for its overload cost. If you do, change "target"
//! in its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

const FILTER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

pub static CARD: CardDef = Printed::MizziumMortars
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, FILTER))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(FILTER)),
            amount: Amount::Fixed(4),
        }),
    ])
    .casting(&[CastingOption::overload(mana("{3}{R}{R}{R}"), 1)])
    .card();
