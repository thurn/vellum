// Generated from the card store by `just card header`: notes go below the end marker.
//! Scurry of Squirrels {2}{G}
//! Creature — Squirrel Scout, 2/2
//!
//! Myriad, myriad (Whenever this creature attacks, for each opponent other than defending player,
//! you may create a token that's a copy of this creature that's tapped and attacking that player or
//! a planeswalker they control. Then do it again. Exile the tokens at end of combat.)
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on target creature
//! you control.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScurryOfSquirrels
    .abilities(&[
        Ability::myriad(),
        Ability::myriad(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCURRY: &str = Card::ScurryOfSquirrels;

    pub const SCENARIOS: &[Scenario] = &[
        // Each instance of myriad makes its own copy, and each copy has the damage trigger.
        Scenario::new("Two instances of myriad each attack the other opponent")
            .seats(3)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[SCURRY, Prop::Vanilla])
            .actions(&[
                ME.attacks_with(SCURRY),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.done_attacking(),
                ME.chooses(DecisionKind::TriggerOrder, SCURRY),
                Resolve,
                ME.yes(),
                Resolve,
                ME.yes(),
                ME.controls(SCURRY, 3),
                // Each of the three creatures dealt damage and gives a counter.
                ME.chooses(DecisionKind::TriggerOrder, SCURRY),
                ME.targets(Prop::Vanilla),
                ME.chooses(DecisionKind::TriggerOrder, SCURRY),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Vanilla),
                stack(0),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 3),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(SCURRY, 1),
                Player(P1).life(18),
                Player(P2).life(16),
            ]),
    ];
}
