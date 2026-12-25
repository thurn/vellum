// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Rebel {2}{B}
//! Creature — Aetherborn Warrior, 3/2
//!
//! Revolt — When this creature enters, if a permanent left the battlefield under your control this
//! turn, target creature an opponent controls gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread aaef2fad48aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulRebel
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .revolt()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .card();
