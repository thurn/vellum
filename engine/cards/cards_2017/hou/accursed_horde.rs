// Generated from the card store by `just card header`: notes go below the end marker.
//! Accursed Horde {3}{B}
//! Creature — Zombie, 3/3
//!
//! {1}{B}: Target attacking Zombie gains indestructible until end of turn. (Damage and effects that
//! say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
// End of the generated card header.
// Phase draft 540608f92b95: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AccursedHorde
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Subtype(Subtype::Zombie), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))])
    .card();
