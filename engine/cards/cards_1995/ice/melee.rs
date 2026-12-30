// Generated from the card store by `just card header`: notes go below the end marker.
//! Melee {4}{R}
//! Instant
//!
//! Cast this spell only during combat on your turn before blockers are declared.
//! You choose which creatures block this combat and how those creatures block.
//! Whenever a creature attacks and isn't blocked this combat, untap it and remove it from combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{KeywordEffect, Subject, TriggerEvent};

/// "You choose which creatures block this combat and how those creatures block."
static YOU_CHOOSE_BLOCKS: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::ChooseBlocks(Players::You),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::Melee
    .cast_only_if(&Condition::During {
        turn: Some(Players::You),
        point: TurnPoint::InPhaseBefore(TurnStep::DeclareBlockers),
    })
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            change_rule(&YOU_CHOOSE_BLOCKS, Duration::EndOfCombat),
            grant_trigger(1),
        ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::AttacksAndIsntBlocked,
                Subject::A(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfCombat),
        )
        .effect(&sequence(&[
            Effect::Untap(Objects::TriggeredOn),
            Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                Objects::TriggeredOn,
            ))),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MELEE: &str = Card::Melee;
    const ASSAULT: &str = Card::RelentlessAssault;
    const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

    /// A creature, and the mana for Melee and two sorceries that each give a combat.
    const TWO_ASSAULTS: [&str; 14] = {
        let mut all = [Card::Mountain; 14];
        all[0] = Prop::Vanilla;
        all
    };

    const FLOTILLA: &str = Card::GoblinFlotilla;
    /// Two attackers and enough mana to cast Relentless Assault and Melee.
    const SECOND_COMBAT: [&str; 11] = {
        let mut all = [Card::Mountain; 11];
        all[0] = Prop::Vanilla;
        all[1] = Prop::GreenWhiteCreature;
        all
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Melee's caster chooses the blocks and unblocked creatures leave combat")
            .battlefield(
                P0,
                &[
                    Prop::GreenWhiteCreature,
                    Prop::Vanilla,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[MELEE])
            .actions(&[
                TO_COMBAT,
                ME.casts(MELEE),
                Resolve,
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.chooses(DecisionKind::BlockTarget, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.tapped(Prop::Vanilla, 0),
                ME.attacking(Prop::Vanilla, 0),
                ME.attacking(Prop::GreenWhiteCreature, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                THEM.controls(Prop::GreenCreature, 0),
            ]),
        // The Flotilla's trigger gives the caster priority at the beginning of combat,
        // including with the app's smart stops.
        Scenario::new("Melee chooses an opponent's blocks in a second combat")
            .interaction(&[ASSAULT, FLOTILLA])
            .battlefield(P0, &SECOND_COMBAT)
            .battlefield(P1, &[FLOTILLA, Prop::GreenCreature])
            .hand(P0, &[MELEE, ASSAULT])
            .actions(&[
                TO_COMBAT,
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(ASSAULT),
                Resolve,
                TO_COMBAT,
                ME.casts(MELEE),
                Resolve,
                Resolve,
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.chooses(DecisionKind::BlockTarget, Prop::GreenWhiteCreature),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.tapped(Prop::Vanilla, 0),
                ME.attacking(Prop::Vanilla, 0),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                THEM.controls(Prop::GreenCreature, 0),
            ]),
        // Its 2013-09-20 ruling. What it did ends with the combat it was cast in.
        Scenario::new("Melee is cast in a second combat and lasts for one")
            .interaction(&[ASSAULT])
            .battlefield(P0, &TWO_ASSAULTS)
            .hand(P0, &[MELEE, ASSAULT, ASSAULT])
            .actions(&[
                TO_COMBAT,
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(ASSAULT),
                Resolve,
                TO_COMBAT,
                ME.casts(MELEE),
                Resolve,
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.casts(ASSAULT),
                Resolve,
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
