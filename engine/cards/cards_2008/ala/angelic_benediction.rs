// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Benediction {3}{W}
//! Enchantment
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! Whenever a creature you control attacks alone, you may tap target creature.
// End of the generated card header.
// Provisional (unread 993a54b10493, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::AngelicBenediction
    .abilities(&[
        Ability::exalted(),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::creature())
            .effect(&may(you(), &Effect::Tap(target()))),
    ])
    .card();
