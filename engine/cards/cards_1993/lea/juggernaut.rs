// Generated from the card store by `just card header`: notes go below the end marker.
//! Juggernaut {4}
//! Artifact Creature — Juggernaut, 5/3
//!
//! This creature attacks each combat if able.
//! This creature can't be blocked by Walls.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Juggernaut
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JUGGERNAUT: &str = Card::Juggernaut;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An able Juggernaut must attack")
            .battlefield(P0, &[JUGGERNAUT, Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.deciding(DecisionKind::Attacker, 2),
                ME.attacks_with(JUGGERNAUT),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
            ]),
        Scenario::new("A tapped Juggernaut stays out of combat")
            .permanents(P0, &[Permanent::new(JUGGERNAUT).tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        Scenario::new("A summoning-sick Juggernaut stays out of combat")
            .battlefield(P0, &[Card::Island; 4])
            .hand(P0, &[JUGGERNAUT])
            .actions(&[
                ME.casts(JUGGERNAUT),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(JUGGERNAUT, 1),
                ME.tapped(JUGGERNAUT, 0),
                THEM.life(20),
            ]),
        Scenario::new("Juggernaut need not pay to attack")
            .interaction(&[Card::Propaganda])
            .battlefield(P0, &[JUGGERNAUT, Card::Island, Card::Island])
            .battlefield(P1, &[Card::Propaganda])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.deciding(DecisionKind::Attacker, 2),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(Card::Island, 0),
                ME.tapped(JUGGERNAUT, 0),
                THEM.life(20),
            ]),
        Scenario::new("Only the Bear can block Juggernaut")
            .interaction(&[Card::WallOfStone, Card::UniversalAutomaton])
            .battlefield(P0, &[JUGGERNAUT])
            .battlefield(
                P1,
                &[
                    Card::WallOfStone,
                    Card::UniversalAutomaton,
                    Prop::GreenCreature,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.deciding(DecisionKind::Blocker, 2),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.controls(JUGGERNAUT, 1),
                THEM.life(20),
            ]),
        Scenario::new("King Solomon's Frogs exiles nothing when Ghostly Flicker returns it")
            .interaction(&["King Solomon's Frogs", "Ghostly Flicker"])
            .seats(4)
            .battlefield(P0, &["King Solomon's Frogs", "Island", "Island", "Island"])
            .hand(P0, &["Ghostly Flicker"])
            .battlefield(P3, &["Juggernaut"])
            .actions(&[
                ME.casts("Ghostly Flicker"),
                ME.targets("King Solomon's Frogs"),
                Resolve,
                ME.has(Zone::Battlefield, "King Solomon's Frogs", 1),
                Player(P3).has(Zone::Battlefield, "Juggernaut", 1),
            ]),
    ];
}
