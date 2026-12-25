// Generated from the card store by `just card header`: notes go below the end marker.
//! Poisoner's Apprentice {2}{B}
//! Creature — Orc Warlock, 2/2
//!
//! Infusion — When this creature enters, target creature an opponent controls gets -4/-4 until end
//! of turn if you gained life this turn.
// End of the generated card header.
// Provisional (unread ae457c6bb75a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoisonersApprentice
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&if_then(
            Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            ),
        ))])
    .flavor_words(&[FlavorWord::new(0, "Infusion")])
    .card();
