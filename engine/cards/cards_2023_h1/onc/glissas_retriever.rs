// Generated from the card store by `just card header`: notes go below the end marker.
//! Glissa's Retriever {5}{G}
//! Creature — Phyrexian Beast, 6/6
//!
//! Haste, toxic 3 (Players dealt combat damage by this creature also get three poison counters.)
//! This creature can't be blocked by creatures with power 2 or less.
//! Corrupted — When this creature dies, exile it. When you do, return up to X target cards from
//! your graveyard to your hand, where X is the number of opponents who have three or more poison
//! counters.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of opponents who have three or more poison counters."
const X: Amount = Amount::PlayersWho(
    Players::EachOpponent,
    &Condition::Compare(
        Amount::PlayerCounters(Players::You, CounterKind::Poison),
        Comparison::AtLeast,
        Amount::Fixed(3),
    ),
);

pub static CARD: CardDef = Printed::GlissasRetriever
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::toxic(3),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::triggered(&Trigger::DIES)
            .effect(&sequence(&[
                exile(Objects::TriggeredOnIn(Zone::Graveyard)),
                Effect::Reflexive {
                    condition: Some(Condition::Did),
                    ability: AbilityIx::new(3),
                    carrying: None,
                    object: None,
                },
            ]))
            .corrupted(),
        // X is counted as this ability is put on the stack and its targets are chosen.
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_amount(
                &X,
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::You),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RETRIEVER: &str = Card::GlissasRetriever;
    const FIRST: &str = Prop::Vanilla;
    const SECOND: &str = Prop::Flier;

    const fn poison(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Poison,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Glissa's Retriever returns a card for each opponent with three poison")
                .seats(3)
                .interaction(&[Card::Murder])
                .player_counters(P1, &[poison(3)])
                .player_counters(P2, &[poison(3)])
                .hand(P0, &[Card::Murder])
                .battlefield(P0, &[RETRIEVER, Card::Swamp, Card::Swamp, Card::Swamp])
                .graveyard(P0, &[FIRST, SECOND])
                .actions(&[
                    ME.casts(Card::Murder),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Exile, RETRIEVER, 1),
                    ME.target_count(2),
                    ME.targets(FIRST),
                    ME.targets(SECOND),
                    Resolve,
                    ME.has(Zone::Hand, FIRST, 1),
                    ME.has(Zone::Hand, SECOND, 1),
                ]),
        ];
}
