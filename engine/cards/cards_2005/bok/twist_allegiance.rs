// Generated from the card store by `just card header`: notes go below the end marker.
//! Twist Allegiance {6}{R}
//! Sorcery
//!
//! You and target opponent each gain control of all creatures the other controls until end of turn.
//! Untap those creatures. Those creatures gain haste until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const YOURS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));
const THEIRS: Objects = permanents_controlled_by(&TARGET_OPPONENT, creature());
const TARGET_OPPONENT: Players = target_player();
/// "Those creatures": every creature either player controls has just changed hands.
const BOTH: Objects = Objects::And(&YOURS, &THEIRS);

pub static CARD: CardDef = Printed::TwistAllegiance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            modify(THEIRS, &[Modification::Control], Duration::EndOfTurn),
            modify(
                Objects::ExceptThose(&YOURS),
                &[Modification::ControlBy(&TARGET_OPPONENT)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(BOTH),
            modify(
                BOTH,
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
