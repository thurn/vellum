// Generated from the card store by `just card header`: notes go below the end marker.
//! Disharmony {2}{R}
//! Instant
//!
//! Cast this spell only during combat before blockers are declared.
//! Untap target attacking creature and remove it from combat. Gain control of that creature until
//! end of turn.
// End of the generated card header.
// Provisional (unread 1ac89387b839, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

pub static CARD: CardDef = Printed::Disharmony
    .cast_only_if(&Condition::All(&[
        Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        },
        Condition::During {
            turn: None,
            point: TurnPoint::BeforeStep(TurnStep::DeclareBlockers),
        },
    ]))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[
            Effect::Untap(target()),
            Effect::Keyword(&KeywordEffect::RemoveFromCombat(target())),
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
