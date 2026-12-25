// Generated from the card store by `just card header`: notes go below the end marker.
//! Painsmith {1}{B}
//! Creature — Human Artificer, 2/1
//!
//! Whenever you cast an artifact spell, you may have target creature get +2/+0 and gain deathtouch
//! until end of turn.
// End of the generated card header.
// Provisional (unread 4eed5e8cf82f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Painsmith
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .target(&TargetSpec::creature())
    .effect(&may(
        you(),
        &modify(
            target(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
