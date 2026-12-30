// Generated from the card store by `just card header`: notes go below the end marker.
//! Illuminate {X}{R}
//! Sorcery
//!
//! Kicker {2}{R} and/or {3}{U} (You may pay an additional {2}{R} and/or {3}{U} as you cast this
//! spell.)
//! Illuminate deals X damage to target creature. If this spell was kicked with its {2}{R} kicker,
//! it deals X damage to that creature's controller. If this spell was kicked with its {3}{U}
//! kicker, you draw X cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Illuminate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            },
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &Effect::DealDamage {
                    to: Recipients::Players(controller_of(target())),
                    amount: Amount::X,
                },
            ),
            if_then(
                Condition::Paid(CastingKind::SecondKicker),
                &Effect::Draw {
                    player: you(),
                    count: Amount::X,
                },
            ),
        ]))])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{2}{R}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{3}{U}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
