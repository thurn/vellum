// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedcradle Witch {G/W}
//! Creature — Elf Shaman, 1/1
//!
//! {2}{G}{W}: Target creature gets +3/+3 until end of turn. Untap that creature.
// End of the generated card header.
// Provisional (unread a70ccf007924, rulings, ui): `just set debt` says what is left to settle.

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
