// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle-Scarred Goblin {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! Whenever this creature becomes blocked, it deals 1 damage to each creature blocking it.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleScarredGoblin
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ]))),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GOBLIN: &str = Card::BattleScarredGoblin;

    pub const SCENARIOS: &[Scenario] = &[
        // Its ruling: the ability triggers once however many creatures block, deals the damage
        // before combat damage, and leaves the Goblin blocked when it destroys them all.
        Scenario::new("Battle-Scarred Goblin kills both blockers and stays blocked")
            .battlefield(P0, &[GOBLIN])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GOBLIN),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Battlefield, GOBLIN, 1),
                THEM.life(20),
            ]),
    ];
}
