// Generated from the card store by `just card header`: notes go below the end marker.
//! War Historian {2}{G}
//! Creature — Human Monk, 3/3
//!
//! Reach
//! This creature has indestructible as long as it attacked a battle this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarHistorian
    .keywords(Keywords::REACH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: Some(Condition::AttackedBattleThisTurn(this())),
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HISTORIAN: &str = Card::WarHistorian;
    const SIEGE: &str = Card::InvasionOfZendikar;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("War Historian survives lethal damage after it attacked a battle")
            .interaction(&[SIEGE])
            .battlefield(P0, &[HISTORIAN, SIEGE])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HISTORIAN),
                ME.chooses(DecisionKind::AttackTarget, SIEGE),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(HISTORIAN, 1),
                THEM.controls(Prop::GreenWhiteCreature, 0),
            ]),
        Scenario::new("War Historian dies to lethal damage after it attacked a player")
            .interaction(&[SIEGE])
            .battlefield(P0, &[HISTORIAN, SIEGE])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HISTORIAN),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(HISTORIAN, 0),
            ]),
        Scenario::new("War Historian loses indestructible as the next turn begins")
            .interaction(&[SIEGE, Card::LightningBolt])
            .battlefield(P0, &[HISTORIAN])
            .permanents(
                P0,
                &[Permanent::new(SIEGE).counters(CounterKind::Defense, 10)],
            )
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(HISTORIAN),
                ME.chooses(DecisionKind::AttackTarget, SIEGE),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(HISTORIAN, 1),
                THEM.casts(Card::LightningBolt),
                THEM.targets(HISTORIAN),
                Resolve,
                ME.controls(HISTORIAN, 0),
            ]),
    ];
}
