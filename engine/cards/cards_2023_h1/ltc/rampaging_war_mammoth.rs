// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging War Mammoth {5}{R}{R}
//! Creature — Elephant, 9/7
//!
//! Trample
//! Cycling {X}{2}{R} ({X}{2}{R}, Discard this card: Draw a card.)
//! When you cycle this card, destroy up to X target artifacts.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingWarMammoth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::cycling(mana("{X}{2}{R}")),
        Ability::when_cycled(&destroy(target())).target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        )),
    ])
    .card();
