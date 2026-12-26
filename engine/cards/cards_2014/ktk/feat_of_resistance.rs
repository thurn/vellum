// Generated from the card store by `just card header`: notes go below the end marker.
//! Feat of Resistance {1}{W}
//! Instant
//!
//! Put a +1/+1 counter on target creature you control. It gains protection from the color of your
//! choice until end of turn. (It can't be blocked, targeted, dealt damage, enchanted, or equipped
//! by anything of that color.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeatOfResistance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
