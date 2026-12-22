// Generated from the card store by `just card header`: notes go below the end marker.
//! Unraveling Mummy {1}{W}{B}
//! Creature — Zombie, 2/3
//!
//! {1}{W}: Target attacking Zombie gains lifelink until end of turn.
//! {1}{B}: Target attacking Zombie gains deathtouch until end of turn.
// End of the generated card header.
// Phase draft 4c3200a320ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnravelingMummy
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Zombie), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Zombie), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
