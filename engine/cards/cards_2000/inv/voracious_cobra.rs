// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Cobra {2}{R}{G}
//! Creature — Snake, 2/2
//!
//! First strike
//! Whenever this creature deals combat damage to a creature, destroy that creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousCobra
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .effect(&destroy(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COBRA: &str = Card::VoraciousCobra;
    const BLOCKER: &str = Prop::GreenWhiteCreature;
    const COLOSSUS: &str = Card::DarksteelColossus;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[COBRA])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The trigger destroys the blocker as soon as the first-strike damage is dealt.
        setup("A 3/3 it deals first-strike damage to is destroyed")
            .battlefield(P1, &[BLOCKER])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COBRA),
                THEM.chooses(DecisionKind::Blocker, BLOCKER),
                advance_to(1, TurnStep::FirstStrikeDamage),
                stack(1),
                Resolve,
                THEM.controls(BLOCKER, 0),
            ]),
        // Each creature dealt damage is an occurrence of its own (see CR 603.2c).
        setup("Blocked by two creatures, it triggers once for each")
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COBRA),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                ME.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                ME.chooses(DecisionKind::DamageDivision, Prop::Flier),
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: COBRA,
                        ability: 0,
                    },
                ),
                advance_to(1, TurnStep::FirstStrikeDamage),
                stack(2),
                Resolve,
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Flier, 0),
            ]),
        setup("An indestructible creature it deals damage to survives")
            .battlefield(P1, &[COLOSSUS])
            .interaction(&[COLOSSUS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COBRA),
                THEM.chooses(DecisionKind::Blocker, COLOSSUS),
                advance_to(1, TurnStep::FirstStrikeDamage),
                stack(1),
                Resolve,
                THEM.controls(COLOSSUS, 1),
            ]),
        // Destroy lets a regeneration shield replace it, so the blocker survives.
        setup("A blocker with a regeneration shield survives")
            .battlefield(P1, &[BLOCKER, Prop::Vanilla, Card::Plains])
            .hand(P1, &[Prop::Regeneration])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(COBRA),
                THEM.passes(),
                THEM.chooses(DecisionKind::Blocker, BLOCKER),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::FirstStrikeDamage),
                stack(1),
                ME.passes(),
                THEM.casts(Prop::Regeneration),
                THEM.targets(BLOCKER),
                Resolve,
                THEM.controls(BLOCKER, 1),
            ]),
        setup("Combat damage to a player does nothing")
            .battlefield(P1, &[BLOCKER])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COBRA),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::FirstStrikeDamage),
                THEM.life(18),
                stack(0),
                THEM.controls(BLOCKER, 1),
            ]),
    ];
}
