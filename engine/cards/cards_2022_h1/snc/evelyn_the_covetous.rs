// Generated from the card store by `just card header`: notes go below the end marker.
//! Evelyn, the Covetous {2}{U/B}{B}{B/R}
//! Legendary Creature — Vampire Rogue, 2/5
//!
//! Flash
//! Whenever Evelyn or another Vampire you control enters, exile the top card of each player's
//! library with a collection counter on it.
//! Once each turn, you may play a card from exile with a collection counter on it if it was exiled
//! by an ability you controlled, and you may spend mana as though it were mana of any color to cast
//! it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VAMPIRE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Vampire),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::EvelynTheCovetous
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::ThisOr(VAMPIRE_YOU_CONTROL),
        ))
        .effect(&sequence(&[
            exile(top_of_library(&Players::EachPlayer, 1)),
            add_counters(those(), CounterKind::Collection, 1),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayFromExileOnceEachTurn {
                cards: with_counter(CounterKind::Collection),
                any_color: true,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
