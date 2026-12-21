// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedcradle Witch {G/W}
//! Creature — Elf Shaman, 1/1
//!
//! {2}{G}{W}: Target creature gets +3/+3 until end of turn. Untap that creature.
// End of the generated card header.
// Phase draft a70ccf007924: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedcradleWitch
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}{W}")))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
