// Generated from the card store by `just card header`: notes go below the end marker.
//! Terminal Criticism {1}{B}
//! Instant
//!
//! Destroy target creature or planeswalker that's blue or red. You gain 1 life.
// End of the generated card header.
// Provisional (unread 5895163bc517, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerminalCriticism
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::BLUE.union(Colors::RED)),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Colors(Colors::BLUE.union(Colors::RED)),
                ]),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 1)]))])
    .card();
