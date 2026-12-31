// Generated from the card store by `just card header`: notes go below the end marker.
//! Feint {R}
//! Instant
//!
//! Tap all creatures blocking target attacking creature. Prevent all combat damage that would be
//! dealt this turn by that creature and each creature blocking it.
// End of the generated card header.

use crate::prelude::*;

/// "Each creature blocking it": read anew for each damage event by the second shield.
const BLOCKERS: Objects = permanents(Filter::All(&[
    creature(),
    Filter::InCombatWith(CombatSide::Blocking, &target()),
]));

pub static CARD: CardDef = Printed::Feint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Attacking]),
        ))
        .effect(&sequence(&[
            Effect::Tap(BLOCKERS),
            prevent_all_combat_damage(target(), PreventSide::By),
            prevent_all_combat_damage(BLOCKERS, PreventSide::By),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FEINT: &str = Card::Feint;
    const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
    const ATTACKER: &str = Prop::GreenCreature;
    const BLOCKER: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Nobody blocks yet as Feint resolves, and the later blocker is covered all the same.
        Scenario::new("Feint covers a creature that blocks after it resolves")
            .battlefield(P0, &[ATTACKER, Card::Mountain])
            .battlefield(P1, &[BLOCKER])
            .hand(P0, &[FEINT])
            .actions(&[
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(ATTACKER),
                ME.casts(FEINT),
                Resolve,
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, BLOCKER),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ATTACKER, 1),
                THEM.controls(BLOCKER, 1),
                THEM.life(20),
            ]),
        Scenario::new("Feint taps the blockers and prevents the combat damage of both sides")
            .battlefield(P0, &[ATTACKER, Card::Mountain])
            .battlefield(P1, &[BLOCKER])
            .hand(P0, &[FEINT])
            .actions(&[
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(ATTACKER),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, BLOCKER),
                ME.casts(FEINT),
                Resolve,
                THEM.tapped(BLOCKER, 1),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ATTACKER, 1),
                THEM.controls(BLOCKER, 1),
                THEM.life(20),
            ]),
        // The first strike damage and the regular damage are both prevented.
        Scenario::new("Feint prevents every combat damage a double striker would deal")
            .interaction(&[Card::FencingAce])
            .battlefield(P0, &[Card::FencingAce, Card::Mountain])
            .hand(P0, &[FEINT])
            .actions(&[
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(Card::FencingAce),
                ME.casts(FEINT),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        // A fight is not combat damage, so both creatures deal theirs.
        Scenario::new("Feint leaves noncombat damage alone")
            .interaction(&[Card::PitFight])
            .battlefield(
                P0,
                &[BLOCKER, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .battlefield(P1, &[BLOCKER])
            .hand(P0, &[FEINT, Card::PitFight])
            .actions(&[
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(BLOCKER),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, BLOCKER),
                ME.casts(FEINT),
                Resolve,
                ME.casts(Card::PitFight),
                Resolve,
                ME.controls(BLOCKER, 0),
                THEM.controls(BLOCKER, 0),
            ]),
    ];
}
