// Generated from the card store by `just card header`: notes go below the end marker.
//! Lore Weaver {3}{U}
//! Creature — Human Wizard, 2/2
//!
//! Partner with Ley Weaver (When this creature enters, target player may put Ley Weaver into their
//! hand from their library, then shuffle.)
//! {5}{U}{U}: Target player draws two cards.
// End of the generated card header.
// Provisional (unread cbcf92570a9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoreWeaver
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Ley Weaver")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Ley Weaver"))),
        Ability::activated(Cost::mana(mana("{5}{U}{U}")))
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 2)),
    ])
    .card();
