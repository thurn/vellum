// Generated from the card store by `just card header`: notes go below the end marker.
//! Erebos's Intervention {X}{B}
//! Instant
//!
//! Choose one —
//! • Target creature gets -X/-X until end of turn. You gain X life.
//! • Exile up to twice X target cards from graveyards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErebossIntervention
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                modify(
                    target(),
                    &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
                    Duration::EndOfTurn,
                ),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::X,
                },
            ]),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &exile(target()),
            &[TargetSpec::up_to_scaled_x(
                2,
                TargetKind::GraveyardCard,
                Filter::Any,
            )],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
