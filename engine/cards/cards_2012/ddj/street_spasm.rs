// Generated from the card store by `just card header`: notes go below the end marker.
//! Street Spasm {X}{R}
//! Instant
//!
//! Street Spasm deals X damage to target creature without flying you don't control.
//! Overload {X}{X}{R}{R} (You may cast this spell for its overload cost. If you do, change "target"
//! in its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

const FILTER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
]);

pub static CARD: CardDef = Printed::StreetSpasm
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, FILTER))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            }),
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(FILTER)),
            amount: Amount::X,
        }),
    ])
    .casting(&[CastingOption::overload(mana("{X}{X}{R}{R}"), 1)])
    .card();
