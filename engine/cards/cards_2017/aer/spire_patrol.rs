// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire Patrol {2}{W}{U}
//! Creature — Human Soldier, 3/2
//!
//! Flying
//! When this creature enters, tap target creature an opponent controls. That creature doesn't untap
//! during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 53b7208d5468, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpirePatrol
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
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
