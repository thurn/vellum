// Generated from the card store by `just card header`: notes go below the end marker.
//! Primitive Justice {1}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may pay {1}{R} and/or {1}{G} any number of times.
//! Destroy target artifact. For each additional {1}{R} you paid, destroy another target artifact.
//! For each additional {1}{G} you paid, destroy another target artifact, and you gain 1 life.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimitiveJustice
    .casting(&[
        CastingOption::Repeated(mana("{1}{R}")),
        CastingOption::Repeated(mana("{1}{G}")),
    ])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one_and_one_for_each_payment(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Paid(PaidAmount::TimesPaid(1)),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
