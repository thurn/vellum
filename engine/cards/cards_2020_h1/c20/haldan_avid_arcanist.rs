// Generated from the card store by `just card header`: notes go below the end marker.
//! Haldan, Avid Arcanist {2}{U}
//! Legendary Creature — Human Wizard, 1/4
//!
//! Partner with Pako, Arcane Retriever (When this creature enters, target player may put Pako into
//! their hand from their library, then shuffle.)
//! You may play lands and cast noncreature spells from among cards you exiled that have fetch
//! counters on them, and you may spend mana as though it were mana of any color to cast those
//! spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaldanAvidArcanist
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Pako, Arcane Retriever")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Pako, Arcane Retriever"),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayFromYourExile {
                cards: with_counter(CounterKind::Fetch),
                spells: Filter::Not(&creature()),
            },
            when: When::AsUsual,
        }),
    ])
    .card();
