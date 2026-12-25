// Generated from the card store by `just card header`: notes go below the end marker.
//! Chillbringer {4}{U}
//! Creature — Elemental, 3/3
//!
//! Flying
//! When this creature enters, tap target creature an opponent controls. It doesn't untap during its
//! controller's next untap step.
// End of the generated card header.
// Provisional (unread c0e449fa5532, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chillbringer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
