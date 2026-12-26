// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Smite {1}{W}
//! Instant
//!
//! Target creature or planeswalker an opponent controls phases out. If that permanent is black,
//! exile it instead. (If it phases out, treat it and anything attached to it as though they don't
//! exist until its controller's next turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineSmite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&if_else(
            Condition::Is(target(), Filter::Colors(Colors::BLACK)),
            &exile(target()),
            &phase_out(target()),
        ))])
    .card();
