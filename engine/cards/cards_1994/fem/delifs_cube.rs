// Generated from the card store by `just card header`: notes go below the end marker.
//! Delif's Cube {1}
//! Artifact
//!
//! {2}, {T}: This turn, when target creature you control attacks and isn't blocked, it assigns no
//! combat damage this turn and you put a cube counter on this artifact.
//! {2}, Remove a cube counter from this artifact: Regenerate target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::DelifsCube
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&delay_with(2, target())),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::Cube)],
        ))
        .target(&TargetSpec::creature())
        .effect(&regenerate(target())),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::AttacksAndIsntBlocked,
                Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&sequence(&[
            change_rule(
                &assigns_combat_damage(carried_object(), Assigns::Nothing),
                Duration::EndOfTurn,
            ),
            add_counters(this(), CounterKind::Cube, 1),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CUBE: &str = Card::DelifsCube;
    const ASSAULT: &str = Card::RelentlessAssault;
    const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Delif's Cube gets a counter in each combat of the turn")
            .interaction(&[ASSAULT])
            .battlefield(
                P0,
                &[
                    CUBE,
                    Prop::Vanilla,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[ASSAULT])
            .actions(&[
                ME.activates(CUBE, 0),
                Resolve,
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.counters(CUBE, CounterKind::Cube, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.casts(ASSAULT),
                Resolve,
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.counters(CUBE, CounterKind::Cube, 2),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        Scenario::new("blocked, the creature gives Delif's Cube no counter")
            .battlefield(
                P0,
                &[CUBE, Prop::GreenWhiteCreature, Card::Island, Card::Island],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(CUBE, 0),
                Resolve,
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                ME.counters(CUBE, CounterKind::Cube, 0),
                THEM.controls(Prop::Vanilla, 0),
            ]),
    ];
}
