// Generated from the card store by `just card header`: notes go below the end marker.
//! Alisaie Leveilleur {2}{W}
//! Legendary Creature — Elf Wizard, 3/2
//!
//! Partner with Alphinaud Leveilleur (When this creature enters, target player may put Alphinaud
//! Leveilleur into their hand from their library, then shuffle.)
//! First strike
//! Dualcast — The second spell you cast each turn costs {2} less to cast.
// End of the generated card header.
// Provisional (unread 4eb310ad8adb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlisaieLeveilleur
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Alphinaud Leveilleur")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Alphinaud Leveilleur"),
        )),
        Ability::rule_change(&RuleChange::nth_spell_costs(
            2,
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        )),
    ])
    .flavor_words(&[FlavorWord::new(2, "Dualcast")])
    .card();
