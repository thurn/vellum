// Generated from the card store by `just card header`: notes go below the end marker.
//! Stolen Vitality {1}{R}
//! Instant
//!
//! Target creature gets +3/+1 until end of turn. If it's your turn, that creature gains trample
//! until end of turn. Otherwise, it gains first strike until end of turn. (A creature with trample
//! can deal excess combat damage to the player or planeswalker it's attacking. A creature with
//! first strike deals combat damage before creatures without first strike.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StolenVitality
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 1)],
                Duration::EndOfTurn,
            ),
            if_else(
                Condition::TurnOf(Players::You),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
