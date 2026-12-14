// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowsing Tyrannodon {1}{G}
//! Creature — Dinosaur, 3/3
//!
//! Defender (This creature can't attack.)
//! As long as you control a creature with power 4 or greater, this creature can attack as though it
//! didn't have defender.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrowsingTyrannodon
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                creature(),
                yours(),
                power_at_least(4),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TYRANNODON: &str = Card::DrowsingTyrannodon;
    const BALOTH: &str = Card::RumblingBaloth;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A lone Tyrannodon can't attack")
            .battlefield(P0, &[TYRANNODON])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(TYRANNODON, 0),
                THEM.life(20),
            ]),
        Scenario::new("The opponent's 4-power creature leaves Tyrannodon's defender in force")
            .interaction(&[BALOTH])
            .battlefield(P0, &[TYRANNODON, Prop::GreenCreature])
            .battlefield(P1, &[BALOTH])
            .actions(&[
                THEM.pt(BALOTH, 4, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.deciding(DecisionKind::Attacker, 2),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        Scenario::new("Tyrannodon stays attacking when its 4-power ally dies")
            .interaction(&[BALOTH, Card::Terror])
            .battlefield(P0, &[TYRANNODON, BALOTH])
            .battlefield(P1, &[Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::Terror])
            .actions(&[
                ME.pt(BALOTH, 4, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(TYRANNODON),
                ME.done_attacking(),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.passes(),
                THEM.casts(Card::Terror),
                THEM.targets(BALOTH),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.has(Zone::Graveyard, BALOTH, 1),
                ME.attacking(TYRANNODON, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
        Scenario::new("Tyrannodon can attack when its own power reaches 4")
            .battlefield(P0, &[TYRANNODON, Prop::Equipment, Card::Plains])
            .actions(&[
                ME.activates(Prop::Equipment, 1),
                Resolve,
                ME.pt(TYRANNODON, 4, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TYRANNODON),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
    ];
}
