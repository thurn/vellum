// Generated from the card store by `just card header`: notes go below the end marker.
//! Benevolent Bodyguard {W}
//! Creature — Human Cleric, 1/1
//!
//! Sacrifice this creature: Target creature you control gains protection from the color of your
//! choice until end of turn.
// End of the generated card header.
// Provisional (unread 24d3fbf41126, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenevolentBodyguard
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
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
