// Generated from the card store by `just card header`: notes go below the end marker.
//! Tam's Resistance {1}{G/U}
//! Sorcery
//!
//! Put a +1/+1 counter on up to one target creature. It gains vigilance until end of turn.
//! Empower Jace 4. (Put four loyalty counters on a Jace token you control. If you don't control
//! one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TamsResistance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
            empower_jace(Amount::Fixed(4)),
        ]))])
    .card()
    .creating(&[&JACE_TOKEN]);
