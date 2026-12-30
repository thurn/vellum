// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunfrill Imitator {2}{G}
//! Creature — Dinosaur, 3/3
//!
//! Whenever this creature attacks, you may have it become a copy of another target Dinosaur you
//! control, except its name is Sunfrill Imitator and it has this ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunfrillImitator
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Dinosaur),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&may(
            you(),
            &become_copy_except(this(), target(), ExceptIx::new(0)),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::Name),
        (4, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::Name("Sunfrill Imitator"),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Dinosaur),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&may(
            you(),
            &become_copy_except(this(), target(), ExceptIx::new(0)),
        ))])
    .card();
