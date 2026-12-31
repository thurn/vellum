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
                ME.targets(ATTACKER),
                Resolve,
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
                THEM.chooses(DecisionKind::Blocker, BLOCKER),
                ME.casts(FEINT),
                ME.targets(ATTACKER),
                Resolve,
                THEM.tapped(BLOCKER, 1),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ATTACKER, 1),
                THEM.controls(BLOCKER, 1),
                THEM.life(20),
            ]),
    ];
}
