// Generated from the card store by `just card header`: notes go below the end marker.
//! Conclave Sledge-Captain {5}{G}
//! Creature — Elephant Soldier, 4/4
//!
//! Backup 1, backup 1, backup 1 (When this creature enters, put a +1/+1 counter on target creature.
//! If that's another creature, it gains the following abilities until end of turn. Each backup
//! ability triggers separately.)
//! Trample
//! Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Printed below the backup abilities, so each of them grants it (`Face::grants`).
const DAMAGE: Ability =
    Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::AddCounters {
        objects: this(),
        kind: CounterKind::PlusOne,
        count: Amount::Carried,
    });

const BACKUP: Ability = backup(&sequence(&backup_effects(
    1,
    &[
        Modification::AddKeywords(Keywords::TRAMPLE),
        Modification::grant(0),
    ],
)));

pub static CARD: CardDef = Printed::ConclaveSledgeCaptain
    .keywords(Keywords::TRAMPLE)
    .abilities(&[BACKUP, BACKUP, BACKUP, DAMAGE])
    .grants(&[DAMAGE])
    .wordings(&[Wording::of(3).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAPTAIN: &str = Card::ConclaveSledgeCaptain;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Three counters make the 2/2 a 5/5 with three instances of the damage trigger. Each
        // puts the 5 damage dealt on it, not its power as that trigger resolves.
        Scenario::new("Three backups on one creature give it three damage triggers")
            .hand(P0, &[CAPTAIN])
            .battlefield(
                P0,
                &[
                    BEAR,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(CAPTAIN),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, CAPTAIN),
                ME.targets(BEAR),
                ME.chooses(DecisionKind::TriggerOrder, CAPTAIN),
                ME.targets(BEAR),
                ME.targets(BEAR),
                Resolve,
                Resolve,
                Resolve,
                ME.pt(BEAR, 5, 5),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
                ME.counters(BEAR, CounterKind::PlusOne, 18),
            ]),
    ];
}
