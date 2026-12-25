// Generated from the card store by `just card header`: notes go below the end marker.
//! Rankle and Torbran {1}{B}{B}{R}{R}
//! Legendary Creature — Faerie Dwarf, 3/4
//!
//! Flying, first strike, haste
//! Whenever Rankle and Torbran deals combat damage to a player or battle, choose any number —
//! • Each player creates a Treasure token.
//! • Each player sacrifices a creature of their choice.
//! • If a source would deal damage to a player or battle this turn, it deals that much damage plus
//! 2 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{DamageMatch, Recipients, Rewrite};

/// "Damage to a player or battle".
const TO_A_PLAYER_OR_BATTLE: DamageMatch = DamageMatch {
    to: Some(Recipients::Both(
        Players::EachPlayer,
        permanents(Filter::Types(Types::BATTLE)),
    )),
    ..DamageMatch::ANY
};

static ANY_NUMBER: Modal = Modal::choose(
    ModeCount::up_to(&Amount::Fixed(3), 3),
    &[
        Mode::new(&create_tokens(each_player(), &TREASURE, 1), &[]),
        Mode::new(&sacrifice_chosen(each_player(), creature(), 1), &[]),
        Mode::new(
            &Effect::ReplaceDamage {
                matching: &TO_A_PLAYER_OR_BATTLE,
                rewrite: Rewrite::Plus(2),
                duration: Duration::EndOfTurn,
            },
            &[],
        ),
    ],
);

pub static CARD: CardDef = Printed::RankleAndTorbran
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::HASTE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_BATTLE)
            .choosing(&ANY_NUMBER),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RANKLE: &str = Card::RankleAndTorbran;
    const SIEGE: &str = Card::InvasionOfZendikar;

    pub const SCENARIOS: &[Scenario] = &[
        // First strike damage makes the ability resolve before the Elk deals its damage, so the
        // Elk deals 4 to the battle.
        Scenario::new("Rankle and Torbran adds 2 to the damage dealt to a battle")
            .interaction(&[SIEGE])
            .battlefield(P0, &[RANKLE, Prop::Vanilla])
            .permanents(
                P0,
                &[Permanent::new(SIEGE).counters(CounterKind::Defense, 10)],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RANKLE),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                ME.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::AttackTarget, SIEGE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                ME.counters(SIEGE, CounterKind::Defense, 6),
                THEM.life(17),
            ]),
    ];
}
