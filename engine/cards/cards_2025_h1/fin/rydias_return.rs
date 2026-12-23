// Generated from the card store by `just card header`: notes go below the end marker.
//! Rydia's Return {3}{G}{G}
//! Sorcery
//!
//! Choose one —
//! • Creatures you control get +3/+3 until end of turn.
//! • Return up to two target permanent cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RydiasReturn
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::PERMANENT), yours()]),
            )],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
