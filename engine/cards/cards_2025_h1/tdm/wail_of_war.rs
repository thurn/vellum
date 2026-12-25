// Generated from the card store by `just card header`: notes go below the end marker.
//! Wail of War {2}{B}
//! Instant
//!
//! Choose one —
//! • Creatures target opponent controls get -1/-1 until end of turn.
//! • Return up to two target creature cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WailOfWar
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        spree: false,
        escalate: ManaCost::NONE,
        shared: None,
        modes: &[
            Mode::new(
                &modify(
                    permanents_controlled_by(&target_player(), creature()),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::opponent()],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::up_to(
                    2,
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
                )],
            ),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
