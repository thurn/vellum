// Generated from the card store by `just card header`: notes go below the end marker.
//! Symmetry Sage {U}
//! Creature — Human Wizard, 0/2
//!
//! Flying
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, target creature you control
//! has base power 2 until end of turn.
// End of the generated card header.
// Provisional (unread 230af163ec80, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SymmetrySage
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&modify(
        target(),
        &[Modification::SetBasePower(&Amount::Fixed(2))],
        Duration::EndOfTurn,
    ))])
    .card();
