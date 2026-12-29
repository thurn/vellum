// Generated from the card store by `just card header`: notes go below the end marker.
//! Choreographed Sparks {R}{R}
//! Instant
//!
//! This spell can't be copied.
//! Choose one or both —
//! • Copy target instant or sorcery spell you control. You may choose new targets for the copy.
//! • Copy target creature spell you control. The copy gains haste and "At the beginning of the end
//! step, sacrifice this token."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChoreographedSparks
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &copy_spell(target()),
                &[TargetSpec::one(
                    TargetKind::Spell,
                    Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &copy_spell_except_keeping_targets(target(), ExceptIx::new(0)),
                &[TargetSpec::one(TargetKind::Spell, creature_you_control())],
            ),
        ],
    ))
    .cant_be_copied()])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .excepts(&[CopyException(&[
        CopyChange::AddKeywords(Keywords::HASTE),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();
