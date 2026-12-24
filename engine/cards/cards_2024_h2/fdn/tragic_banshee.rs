// Generated from the card store by `just card header`: notes go below the end marker.
//! Tragic Banshee {4}{B}
//! Creature — Spirit, 5/3
//!
//! Morbid — When this creature enters, target creature an opponent controls gets -1/-1 until end of
//! turn. If a creature died this turn, that creature gets -13/-13 until end of turn instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TragicBanshee
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-13, -13)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
        ))])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();

