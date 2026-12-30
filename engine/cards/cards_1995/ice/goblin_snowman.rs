// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Snowman {3}{R}
//! Creature — Goblin, 1/1
//!
//! Whenever this creature blocks, prevent all combat damage that would be dealt to and dealt by it
//! this turn.
//! {T}: This creature deals 1 damage to target creature it's blocking.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature it's blocking".
const BLOCKED_BY_THIS: TargetSpec = TargetSpec::permanent(Filter::All(&[
    creature(),
    Filter::InCombatWith(CombatSide::BlockedBy, &this()),
]));

pub static CARD: CardDef = Printed::GoblinSnowman
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&prevent_all_combat_damage(this(), PreventSide::ToAndBy)),
        Ability::activated(Cost::TAP)
            .target(&BLOCKED_BY_THIS)
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SNOWMAN: &str = Card::GoblinSnowman;

    pub const SCENARIOS: &[Scenario] = &[
        // The 2/1 would deal Goblin Snowman lethal damage and die to its 1 power.
        Scenario::new("Goblin Snowman blocks and no combat damage is dealt to or by it")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SNOWMAN])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                THEM.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::Blocker, SNOWMAN),
                Resolve,
                advance_to(2, TurnStep::PostcombatMain),
                ME.controls(SNOWMAN, 1),
                THEM.controls(Prop::Vanilla, 1),
                ME.life(20),
            ]),
        Scenario::new("Goblin Snowman pings the creature it is blocking")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SNOWMAN])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                THEM.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::Blocker, SNOWMAN),
                Resolve,
                THEM.passes(),
                ME.activates(SNOWMAN, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
