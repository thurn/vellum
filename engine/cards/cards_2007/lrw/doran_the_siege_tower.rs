// Generated from the card store by `just card header`: notes go below the end marker.
//! Doran, the Siege Tower {W}{B}{G}
//! Legendary Creature — Treefolk Shaman, 0/5
//!
//! Each creature assigns combat damage equal to its toughness rather than its power.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoranTheSiegeTower
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        },
        Assigns::Toughness,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DORAN: &str = Card::DoranTheSiegeTower;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Doran attacks and assigns 5 combat damage")
            .battlefield(P0, &[DORAN])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DORAN),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(15),
            ]),
        Scenario::new("A 2/3 blocker assigns 3 combat damage under Doran")
            .interaction(&[Card::DeadReveler])
            .battlefield(P0, &[Prop::GreenWhiteCreature])
            .battlefield(P1, &[DORAN, Card::DeadReveler])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                THEM.chooses(DecisionKind::Blocker, Card::DeadReveler),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                ME.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("Doran's power stays 0 for effects that check power")
            .interaction(&[Card::WarpingWail])
            .battlefield(P0, &[DORAN, Card::Wastes, Card::Wastes])
            .hand(P0, &[Card::WarpingWail])
            .actions(&[
                ME.casts(Card::WarpingWail),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                ME.has(Zone::Exile, DORAN, 1),
            ]),
        Scenario::new("Trample assigns excess over lethal damage using toughness")
            .interaction(&[Card::EnragedHuorn])
            .battlefield(P0, &[DORAN, Card::EnragedHuorn])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::EnragedHuorn),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                THEM.life(18),
            ]),
        Scenario::new("First strike assigns combat damage equal to toughness")
            .interaction(&[Card::VampireHexmage])
            .battlefield(P0, &[DORAN, Card::VampireHexmage])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::VampireHexmage),
                ME.done_attacking(),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::EndOfCombat),
                ME.has(Zone::Graveyard, Card::VampireHexmage, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
