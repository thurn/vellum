// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Night Together {3}{R}{G}
//! Sorcery
//!
//! Choose two target creatures. Untap them. Put two +1/+1 counters on each of them. They gain
//! vigilance, indestructible, and haste until end of turn. After this main phase, there is an
//! additional combat phase. Only the chosen creatures can attack during that combat phase.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastNightTogether
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(2, TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            Effect::Untap(target()),
            add_counters(target(), CounterKind::PlusOne, 2),
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::VIGILANCE
                        .union(Keywords::INDESTRUCTIBLE)
                        .union(Keywords::HASTE),
                )],
                Duration::EndOfTurn,
            ),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat],
                only: None,
            }),
            Effect::Keyword(&KeywordEffect::CombatOnly(target())),
        ]))])
    .card();
