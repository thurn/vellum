// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashnod's Intervention {B}
//! Instant
//!
//! Until end of turn, target creature gets +2/+0 and gains "When this creature dies or is put into
//! exile from the battlefield, return it to its owner's hand."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "When this creature dies or is put into exile from the battlefield, return it to its owner's
/// hand."
const RETURNS_TO_HAND: Ability =
    Ability::triggered(&Trigger::of(TriggerEvent::DiesOrExiled, Subject::This)).effect(&sequence(
        &[
            return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard)),
            return_to_hand(Objects::TriggeredOnIn(Zone::Exile)),
        ],
    ));

pub static CARD: CardDef = Printed::AshnodsIntervention
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0), Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[RETURNS_TO_HAND])
    .wordings(&[Wording::of_grant(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
