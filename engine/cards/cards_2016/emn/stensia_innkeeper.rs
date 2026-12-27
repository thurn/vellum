// Generated from the card store by `just card header`: notes go below the end marker.
//! Stensia Innkeeper {3}{R}
//! Creature — Vampire, 3/3
//!
//! When this creature enters, tap target land an opponent controls. That land doesn't untap during
//! its controller's next untap step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StensiaInnkeeper
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Land)),
        (2, Reference::It),
    ])])
    .card();
