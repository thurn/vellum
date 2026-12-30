// Generated from the card store by `just card header`: notes go below the end marker.
//! Tokka & Rahzar, Terrible Twos {B/R}{B/R}
//! Legendary Creature — Turtle Wolf Mutant, 3/2
//!
//! This spell can't be countered.
//! Menace
//! Whenever a player casts a spell, if the amount of mana spent to cast it was less than its mana
//! value, Tokka & Rahzar deal 3 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TokkaRahzarTerribleTwos
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::LessThan,
                Amount::ManaValue(Objects::TriggeredOn),
            ))
            .effect(&deal_damage_to(that_player(), 3)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It), (2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOKKA: &str = Card::TokkaRahzarTerribleTwos;
    const BEARS: &str = Prop::GreenCreature;
    const BOLT: &str = Card::LightningBolt;
    const TWINCAST: &str = Card::Twincast;
    const FAST_FORWARD: &str = Card::FastForward;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A copy was never cast, so no mana spent on it is compared")
            .interaction(&[BOLT, TWINCAST])
            .battlefield(P0, &[TOKKA, Card::Mountain, Card::Island, Card::Island])
            .hand(P0, &[BOLT, TWINCAST])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.casts(TWINCAST),
                // Twincast targets the one spell; the copy keeps its target.
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                ME.life(20),
                THEM.life(14),
            ]),
        // Fast Forward's mana value is 5, and after one attacked opponent it costs {3}{R}.
        Scenario::new("A spell cast for less than its mana value deals 3 damage to its caster")
            .interaction(&[FAST_FORWARD])
            .battlefield(
                P0,
                &[
                    TOKKA,
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[FAST_FORWARD])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(FAST_FORWARD),
                Resolve,
                ME.life(17),
            ]),
    ];
}
