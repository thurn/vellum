// Generated from the card store by `just card header`: notes go below the end marker.
//! Midvast Protector {3}{W}
//! Creature — Human Wizard, 2/3
//!
//! When this creature enters, target creature you control gains protection from the color of your
//! choice until end of turn.
// End of the generated card header.
// Provisional (unread 1f4fbfc6b971, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidvastProtector
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        ))])
    .card();
