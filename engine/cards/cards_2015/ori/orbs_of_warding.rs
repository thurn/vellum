// Generated from the card store by `just card header`: notes go below the end marker.
//! Orbs of Warding {5}
//! Artifact
//!
//! You have hexproof. (You can't be the target of spells or abilities your opponents control.)
//! If a creature would deal damage to you, prevent 1 of that damage.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Damage any creature would deal to you.
static FROM_CREATURES: DamageMatch = DamageMatch {
    source: creature(),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

pub static CARD: CardDef = Printed::OrbsOfWarding
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::prevents_some_damage(&FROM_CREATURES, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ORBS: &str = Card::OrbsOfWarding;
    const BEARS: &str = Card::GrizzlyBears;
    const BOLT: &str = Card::LightningBolt;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        // Each attacking creature has 1 of its combat damage to you prevented, and hexproof
        // keeps opponents from targeting you with spells.
        Scenario::new("Orbs of Warding prevents 1 damage per creature and grants hexproof")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ORBS])
            .battlefield(P1, &[BEARS, BEARS, MOUNTAIN])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                // Only Grizzly Bears are legal targets; P0 has hexproof.
                THEM.targets(BEARS),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEARS),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(19),
            ]),
        // Two Orbs of Warding are cumulative: 2 damage prevented per creature.
        Scenario::new("two Orbs of Warding prevent 2 damage from a 2/2 creature")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[ORBS, ORBS])
            .battlefield(P1, &[BEARS])
            .actions(&[
                THEM.attacks_with(BEARS),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
            ]),
        // Prevention applies once per creature source: two 2/2 attackers each deal 1 damage.
        Scenario::new("Orbs of Warding prevents 1 damage from each attacking creature")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[ORBS])
            .battlefield(P1, &[BEARS, BEARS])
            .actions(&[
                THEM.attacks_with(BEARS),
                THEM.attacks_with(BEARS),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
    ];
}
