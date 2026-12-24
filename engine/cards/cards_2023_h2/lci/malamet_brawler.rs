// Generated from the card store by `just card header`: notes go below the end marker.
//! Malamet Brawler {1}{G}
//! Creature — Cat Warrior, 2/2
//!
//! Whenever this creature attacks, target attacking creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 85900ec70388, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalametBrawler
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))])
    .card();
