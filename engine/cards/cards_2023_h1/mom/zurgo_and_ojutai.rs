// Generated from the card store by `just card header`: notes go below the end marker.
//! Zurgo and Ojutai {2}{U}{R}{W}
//! Legendary Creature — Orc Dragon, 4/4
//!
//! Flying, haste
//! Zurgo and Ojutai has hexproof as long as it entered this turn.
//! Whenever one or more Dragons you control deal combat damage to a player or battle, look at the
//! top three cards of your library. Put one of them into your hand and the rest on the bottom of
//! your library in any order. You may return one of those Dragons to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZurgoAndOjutai
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::EnteredThisTurn(this())),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(&Trigger::combat_damage_batch_or_battle(
            Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()]),
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            dig(you(), 3, taken_into_hand(1), LibraryOrder::Any),
            sequence(&[
                may_choose(
                    you(),
                    Objects::Carried,
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZURGO: &str = Card::ZurgoAndOjutai;
    const SIEGE: &str = Card::InvasionOfZendikar;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Zurgo and Ojutai returns itself to hand after it damages a battle")
                .interaction(&[SIEGE])
                .battlefield(P0, &[ZURGO])
                .permanents(
                    P0,
                    &[Permanent::new(SIEGE).counters(CounterKind::Defense, 10)],
                )
                .library(P0, &[Card::Plains; 4])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(ZURGO),
                    ME.chooses(DecisionKind::AttackTarget, SIEGE),
                    advance_to(1, TurnStep::CombatDamage),
                    ME.counters(SIEGE, CounterKind::Defense, 6),
                    stack(1),
                    Resolve,
                    ME.has(Zone::Hand, Card::Plains, 1),
                    ME.yes(),
                    ME.has(Zone::Hand, ZURGO, 1),
                    ME.controls(ZURGO, 0),
                ]),
        ];
}
