// Generated from the card store by `just card header`: notes go below the end marker.
//! Reptilian Recruiter {3}{R}{R}
//! Creature — Lizard Warrior, 4/2
//!
//! Trample
//! When this creature enters, choose target creature. If that creature's power is 2 or less or if
//! you control another Lizard, gain control of that creature until end of turn, untap it, and it
//! gains haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReptilianRecruiter
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&if_then(
        Condition::Any(&[
            Condition::Compare(
                Amount::Power(target()),
                Comparison::AtMost,
                Amount::Fixed(2),
            ),
            Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Lizard),
                    yours(),
                ])))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ]),
        &sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]),
    ))
    .target(&TargetSpec::creature())])
    .card();
