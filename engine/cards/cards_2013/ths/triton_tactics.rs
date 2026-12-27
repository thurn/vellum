// Generated from the card store by `just card header`: notes go below the end marker.
//! Triton Tactics {U}
//! Instant
//!
//! Up to two target creatures each get +0/+3 until end of turn. Untap those creatures. At this
//! turn's next end of combat, tap each creature that was blocked by one of those creatures this
//! turn and it doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TritonTactics
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(0, 3)],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(target()),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sequence(&[
                Effect::Tap(Objects::BlockedEarlierBy(&carried_object())),
                skip_next_untap(Objects::BlockedEarlierBy(&carried_object())),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
