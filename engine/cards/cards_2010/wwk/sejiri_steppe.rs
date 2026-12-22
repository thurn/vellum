// Generated from the card store by `just card header`: notes go below the end marker.
//! Sejiri Steppe
//! Land
//!
//! This land enters tapped.
//! When this land enters, target creature you control gains protection from the color of your
//! choice until end of turn.
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft ceadf2a1122a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SejiriSteppe
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();
