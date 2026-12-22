// Generated from the card store by `just card header`: notes go below the end marker.
//! Safewright Cavalry {3}{G}
//! Creature — Elf Warrior, 4/4
//!
//! This creature can't be blocked by more than one creature.
//! {5}: Target Elf you control gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft ee4733ba4ba0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SafewrightCavalry
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
        Ability::activated(Cost::mana(mana("{5}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
