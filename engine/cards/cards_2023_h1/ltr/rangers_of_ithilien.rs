// Generated from the card store by `just card header`: notes go below the end marker.
//! Rangers of Ithilien {2}{U}{U}
//! Creature — Human Ranger, 3/3
//!
//! Vigilance
//! When this creature enters, gain control of up to one target creature with lesser power for as
//! long as you control this creature. Then the Ring tempts you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RangersOfIthilien
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&sequence(&[
        modify(
            target(),
            &[Modification::Control],
            Duration::WhileSource(SourceBound::YOU_CONTROL),
        ),
        ring_tempts(you()),
    ]))
    .target(&TargetSpec::up_to_one(
        TargetKind::Permanent,
        Filter::All(&[
            creature(),
            Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
        ]),
    ))])
    .card()
    .creating(&crate::designations::RING_LEVELS);
