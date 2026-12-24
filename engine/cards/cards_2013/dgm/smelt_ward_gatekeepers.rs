// Generated from the card store by `just card header`: notes go below the end marker.
//! Smelt-Ward Gatekeepers {3}{R}
//! Creature — Human Warrior, 2/4
//!
//! When this creature enters, if you control two or more Gates, gain control of target creature an
//! opponent controls until end of turn. Untap that creature. It gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 59034d687b77, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmeltWardGatekeepers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Gate),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
