// Generated from the card store by `just card header`: notes go below the end marker.
//! Refute Destiny {1}{W}
//! Sorcery
//!
//! Exile target creature or planeswalker that's green or blue. Surveil 1. (Look at the top card of
//! your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 7742bf52f16f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RefuteDestiny
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN.union(Colors::BLUE)),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Colors(Colors::GREEN.union(Colors::BLUE)),
                ]),
            ]),
        ))
        .effect(&sequence(&[exile(target()), surveil(you(), 1)]))])
    .card();
