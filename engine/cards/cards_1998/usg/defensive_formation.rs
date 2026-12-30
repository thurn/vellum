// Generated from the card store by `just card header`: notes go below the end marker.
//! Defensive Formation {W}
//! Enchantment
//!
//! Rather than the attacking player, you assign the combat damage of each creature attacking you.
//! You can divide that creature's combat damage as you choose among any of the creatures blocking
//! it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature attacking you", which leaves out one attacking a planeswalker you control.
const ATTACKING_YOU: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AttackingPlayer(&Players::You),
]));

pub static CARD: CardDef = Printed::DefensiveFormation
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        ATTACKING_YOU,
        Assigns::DividedByYou,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FORMATION: &str = Card::DefensiveFormation;
    const TRAMPLER: &str = Card::ColossalDreadmaw;

    pub const SCENARIOS: &[Scenario] = &[
        // Colossal Dreadmaw's 6 damage would kill both blockers and trample over for 2. The player
        // attacked puts it all on one of them.
        Scenario::new("the player attacked puts all of a trampler's damage on one of two blockers")
            .interaction(&[TRAMPLER])
            .battlefield(P0, &[TRAMPLER])
            .battlefield(P1, &[FORMATION, Prop::Vanilla, Prop::GreenWhiteCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TRAMPLER),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                THEM.answers(DecisionKind::DamageDivision, Pick::Number { n: 6 }),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::GreenWhiteCreature, 1),
                THEM.life(20),
            ]),
        Scenario::new("on an opponent's turn its controller spares the creature they want to keep")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[FORMATION, Prop::Vanilla, Prop::GreenCreature])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenWhiteCreature),
                ME.chooses(DecisionKind::Blocker, Prop::Vanilla),
                ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                // Three points would kill both.
                ME.answers(DecisionKind::DamageDivision, Pick::Number { n: 3 }),
                advance_to(2, TurnStep::PostcombatMain),
                ME.controls(Prop::Vanilla, 0),
                ME.controls(Prop::GreenCreature, 1),
                THEM.controls(Prop::GreenWhiteCreature, 0),
            ]),
        Scenario::new("a lone blocker takes all of a trampler's damage")
            .interaction(&[TRAMPLER])
            .battlefield(P0, &[TRAMPLER])
            .battlefield(P1, &[FORMATION, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TRAMPLER),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(Prop::Vanilla, 0),
                THEM.life(20),
            ]),
        Scenario::new("the attacking player divides the damage of a planeswalker's attacker")
            .battlefield(P0, &[Prop::GreenWhiteCreature])
            .battlefield(
                P1,
                &[
                    FORMATION,
                    Prop::Planeswalker,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.answers(
                    DecisionKind::AttackTarget,
                    Pick::Card {
                        card: Prop::Planeswalker,
                    },
                ),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.chooses(DecisionKind::DamageDivision, Prop::GreenCreature),
                ME.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::GreenCreature, 0),
            ]),
    ];
}
