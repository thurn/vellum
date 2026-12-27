// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefield Thaumaturge {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! Each instant and sorcery spell you cast costs {1} less to cast for each creature it targets.
//! Heroic — Whenever you cast a spell that targets this creature, this creature gains hexproof
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlefieldThaumaturge
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            instant_or_sorcery(),
            SpellCost::LessPerCreatureTarget(1),
        )),
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THAUMATURGE: &str = Card::BattlefieldThaumaturge;
    const WRAP: &str = Card::WrapInFlames;
    const PRESENCE: &str = Card::AjanisPresence;

    pub const SCENARIOS: &[Scenario] = &[
        // {3}{R} less {1} for each targeted creature: targeting two creatures costs {1}{R}.
        Scenario::new("reduces instant or sorcery cost by 1 per targeted creature")
            .interaction(&[WRAP])
            .battlefield(P0, &[THAUMATURGE, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[WRAP])
            .actions(&[
                ME.casts(WRAP),
                ME.deciding(DecisionKind::TargetCount, 2),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Flier),
                ME.tapped(Card::Mountain, 2),
                Resolve,
                ME.has(Zone::Graveyard, WRAP, 1),
            ]),
        // {W} + Strive {2}{W} less {2} for two creature targets = {W}{W}; heroic triggers on self.
        Scenario::new("reduces strive cost and triggers heroic when targeting itself")
            .interaction(&[PRESENCE])
            .battlefield(
                P0,
                &[THAUMATURGE, Prop::Vanilla, Card::Plains, Card::Plains],
            )
            .battlefield(P1, &[Prop::Flier])
            .hand(P0, &[PRESENCE])
            .actions(&[
                ME.casts(PRESENCE),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                ME.targets(THAUMATURGE),
                ME.targets(Prop::Vanilla),
                ME.tapped(Card::Plains, 2),
                // Heroic resolves above Ajani's Presence.
                stack(2),
                Resolve,
                stack(1),
                Resolve,
                ME.pt(THAUMATURGE, 3, 2),
                ME.pt(Prop::Vanilla, 3, 2),
            ]),
    ];
}
