// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Defeat {W}
//! Instant
//!
//! Exile target white creature that's attacking or blocking. If it was a Gideon planeswalker, you
//! gain 5 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GideonsDefeat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::All(&[
                    Filter::Subtype(Subtype::Gideon),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ),
            &sequence(&[exile(target()), gain_life(you(), 5)]),
            &exile(target()),
        ))])
    .card();
