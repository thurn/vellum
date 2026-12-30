// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigorous Charge {G}
//! Instant
//!
//! Kicker {W} (You may pay an additional {W} as you cast this spell.)
//! Target creature gains trample until end of turn. Whenever that creature deals combat damage this
//! turn, if this spell was kicked, you gain life equal to that damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigorousCharge
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Paid(CastingKind::Kicker),
                    &delay_with(1, target()),
                ),
            ])),
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    vellum_card::Subject::Carried(Filter::Any),
                    vellum_card::Dealing::Combat,
                    vellum_card::DealtTo::Anything,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
