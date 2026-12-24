// Generated from the card store by `just card header`: notes go below the end marker.
//! Tinybones, Bauble Burglar {1}{B}
//! Legendary Creature — Skeleton Rogue, 1/3
//!
//! Whenever an opponent discards a card, exile it from their graveyard with a stash counter on it.
//! During your turn, you may play cards you don't own with stash counters on them from exile, and
//! mana of any type can be spent to cast those spells.
//! {3}{B}, {T}: Each opponent discards a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A card that went somewhere else instead, as madness exiles it, is not exiled from there.
const DISCARDED: Objects =
    Objects::Matching(&Objects::TriggeredOn, Filter::InZone(Zone::Graveyard));

pub static CARD: CardDef = Printed::TinybonesBaubleBurglar
    .abilities(&[
        Ability::triggered(&Trigger::discards(each_opponent())).effect(&sequence(&[
            exile(DISCARDED),
            add_counters(those(), CounterKind::Stash, 1),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayFromExile {
                cards: Filter::All(&[
                    Filter::Not(&Filter::Owned(&Players::You)),
                    with_counter(CounterKind::Stash),
                ]),
                any_mana: true,
            },
            when: When::AsUsual,
        })
        .only_if(&Condition::TurnOf(Players::You)),
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::TAP]))
            .effect(&discard(each_opponent(), 1))
            .as_a_sorcery(),
    ])
    .card();
