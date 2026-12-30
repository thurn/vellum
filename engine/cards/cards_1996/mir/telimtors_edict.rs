// Generated from the card store by `just card header`: notes go below the end marker.
//! Telim'Tor's Edict {R}
//! Instant
//!
//! Exile target permanent you own or control.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelimtorsEdict
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Owned(&Players::You),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[exile(target()), delay(1)])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
