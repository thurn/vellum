// Generated from the card store by `just card header`: notes go below the end marker.
//! Bria, Riptide Rogue {2}{U}{R}
//! Legendary Creature — Otter Rogue, 3/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Other creatures you control have prowess. (If a creature has multiple instances of prowess, each
//! triggers separately.)
//! Whenever you cast a noncreature spell, target creature you control can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BriaRiptideRogue
    .abilities(&[
        Ability::prowess(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(creature_you_control())),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::prowess()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The chosen creature has the granted prowess and can't be blocked.
        Scenario::new("Bria's other creature gets prowess and can't be blocked")
            .interaction(&[Card::DarkRitual])
            .battlefield(
                P0,
                &[Card::BriaRiptideRogue, Card::GrizzlyBears, Card::Swamp],
            )
            .battlefield(P1, &[Card::GrizzlyBears])
            .hand(P0, &[Card::DarkRitual])
            .actions(&[
                ME.casts(Card::DarkRitual),
                // The unblockable trigger goes on the stack last, so it resolves first.
                ME.chooses(DecisionKind::TriggerOrder, Card::GrizzlyBears),
                ME.chooses(DecisionKind::TriggerOrder, Card::BriaRiptideRogue),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.pt(Card::GrizzlyBears, 3, 3),
                ME.pt(Card::BriaRiptideRogue, 4, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::GrizzlyBears),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];
}
