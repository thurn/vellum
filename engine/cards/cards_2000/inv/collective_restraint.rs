// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Restraint {3}{U}
//! Enchantment
//!
//! Domain — Creatures can't attack you unless their controller pays {X} for each creature they
//! control that's attacking you, where X is the number of basic land types among lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TAX: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackCostBy(&Amount::Distinct(
        Quality::BasicLandType,
        &permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])),
    )),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::CollectiveRestraint
    .abilities(&[Ability::rule_change(&TAX).domain()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESTRAINT: &str = Card::CollectiveRestraint;

    pub const SCENARIOS: &[Scenario] = &[
        // "A creature that can't attack you can still attack a planeswalker you control", for free.
        Scenario::new("attacking a planeswalker of its controller costs nothing")
            .battlefield(P0, &[Prop::Vanilla, Card::Mountain])
            .battlefield(P1, &[RESTRAINT, Prop::Planeswalker, Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.answers(
                    DecisionKind::AttackTarget,
                    Pick::Card {
                        card: Prop::Planeswalker,
                    },
                ),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(Card::Mountain, 0),
                ME.tapped(Prop::Vanilla, 1),
                THEM.life(20),
            ]),
        // Its controller's own creatures attack for free, and the opponent's pay on their turn.
        Scenario::new("an opponent pays on their own turn")
            .battlefield(P0, &[RESTRAINT, Card::Plains, Card::Island])
            .battlefield(P1, &[Prop::Vanilla, Card::Mountain, Card::Mountain])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::DeclareAttackers),
                THEM.tapped(Card::Mountain, 2),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
        // Two Plains and an Island are two basic land types, so each attacker costs {2}: four of
        // the five Mountains pay for two creatures, and the third one can't attack.
        Scenario::new("each attacker costs one mana for each basic land type, not for each land")
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::Flier,
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[RESTRAINT, Card::Plains, Card::Plains, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::Flier),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.tapped(Card::Mountain, 4),
                ME.tapped(Prop::GreenCreature, 0),
            ]),
        // The attacking player's own lands don't count, and with none of its controller's the cost
        // is {0}, which isn't asked for.
        Scenario::new("attacking is free while its controller has no basic land type")
            .battlefield(P0, &[Prop::Vanilla, Card::Mountain, Card::Forest])
            .battlefield(P1, &[RESTRAINT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.tapped(Card::Mountain, 0),
                ME.tapped(Card::Forest, 0),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
        Scenario::new("with all five basic land types a creature costs five mana")
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(
                P1,
                &[
                    RESTRAINT,
                    Card::Plains,
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Forest,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.tapped(Card::Mountain, 5),
                ME.tapped(Prop::Flier, 0),
            ]),
    ];
}
