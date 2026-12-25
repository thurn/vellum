// Generated from the card store by `just card header`: notes go below the end marker.
//! Alphinaud Leveilleur {3}{U}
//! Legendary Creature — Elf Wizard, 2/4
//!
//! Partner with Alisaie Leveilleur (When this creature enters, target player may put Alisaie
//! Leveilleur into their hand from their library, then shuffle.)
//! Vigilance
//! Eukrasia — Whenever you cast your second spell each turn, draw a card.
// End of the generated card header.
// Provisional (unread b281c0fee62d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlphinaudLeveilleur
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Alisaie Leveilleur")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Alisaie Leveilleur"),
        )),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&draw(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(2, "Eukrasia")])
    .card();
