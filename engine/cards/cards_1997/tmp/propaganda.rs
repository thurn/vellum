// Generated from the card store by `just card header`: notes go below the end marker.
//! Propaganda {2}{U}
//! Enchantment
//!
//! Creatures can't attack you unless their controller pays {2} for each creature they control
//! that's attacking you.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Propaganda
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackCost(ManaCost::generic(2)),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// A four-seat game in P0's first main phase, each commander in its owner's command zone.
    const POD: Scenario = Scenario::new("pod")
        .seats(4)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[Prop::Flier])
        .command_zone(P1, &[Prop::Flier])
        .command_zone(P2, &[Prop::Flier])
        .command_zone(P3, &[Prop::Flier])
        .library(P0, &[Card::Plains, Card::Plains])
        .library(P1, &[Card::Plains, Card::Plains])
        .library(P2, &[Card::Plains, Card::Plains])
        .library(P3, &[Card::Plains, Card::Plains]);

    pub const SCENARIOS: &[Scenario] = &[
        // CR 802.3a: each player's cost counts only the creatures attacking that player. Two
        // Plains pay for Vanilla attacking P1, and a second creature may still attack P2 for
        // free. The enumerating reference for combat priced every attacker at P1's cost and
        // called the second attack unpayable, so a four-player game failed its check.
        POD.titled("with one attacker paid for, another attacks an untaxed player free")
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::GrizzlyBears,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::Propaganda])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                // Done and Grizzly Bears.
                ME.deciding(DecisionKind::Attacker, 2),
                ME.attacks_with(Card::GrizzlyBears),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.tapped(Card::Plains, 2),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P1).life(38),
                Player(P2).life(38),
            ]),
        // CR 802.3a: with every opponent taxing attacks, a creature may attack the one whose
        // cost can be paid. Two Plains pay P2's {2} though not P1's {4}; the engine priced
        // each attacker at the dearest cost and offered none.
        POD.titled("a creature attacks the opponent whose Propaganda it can pay for")
            .battlefield(P0, &[Card::GrizzlyBears, Card::Plains, Card::Plains])
            .battlefield(P1, &[Card::Propaganda, Card::Propaganda])
            .battlefield(P2, &[Card::Propaganda])
            .battlefield(P3, &[Card::Propaganda])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                // Done and Grizzly Bears.
                ME.deciding(DecisionKind::Attacker, 2),
                ME.attacks_with(Card::GrizzlyBears),
                // P2 and P3, whose {2} two Plains pay; not P1, whose {4} they don't.
                ME.deciding(DecisionKind::AttackTarget, 2),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.tapped(Card::Plains, 2),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P2).life(38),
            ]),
        // CR 613.1f applies ability-removing effects to the objects they specify;
        // Humility removes creature abilities, not Propaganda's enchantment ability.
        Scenario::new("Humility does not remove Propaganda's attack cost")
            .interaction(&[Card::Humility])
            .battlefield(P0, &[Prop::Vanilla, Card::Island, Card::Island])
            .battlefield(P1, &[Card::Propaganda, Card::Humility])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.tapped(Card::Island, 2),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(19),
            ]),
        // CR 508.1f leaves a creature with vigilance untapped when it attacks, so its mana
        // ability remains available to pay the attack cost in CR 508.1h.
        Scenario::new("a vigilant Gold Myr pays for its attack under Propaganda")
            .interaction(&[Card::GoldMyr, Card::Vigilance])
            .hand(P0, &[Card::Vigilance])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::GoldMyr).tapped(),
                    Permanent::new(Card::Plains),
                ],
            )
            .battlefield(P1, &[Card::Propaganda])
            .actions(&[
                ME.casts(Card::Vigilance),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::GoldMyr),
                advance_to(3, TurnStep::DeclareAttackers),
                ME.tapped(Card::GoldMyr, 1),
                ME.tapped(Card::Plains, 1),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(19),
            ]),
        // CR 508.1d does not require a player to pay a cost to attack.
        Scenario::new("a required attacker may stay home rather than pay Propaganda")
            .interaction(&[Card::BloodrockCyclops])
            .battlefield(P0, &[Card::BloodrockCyclops, Card::Island, Card::Island])
            .battlefield(P1, &[Card::Propaganda])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.deciding(DecisionKind::Attacker, 2),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(Card::Island, 0),
                THEM.life(20),
            ]),
        // CR 508.1h pays attack costs after attackers are declared.
        Scenario::new("a required attacker can pay to attack under Propaganda")
            .interaction(&[Card::BloodrockCyclops])
            .battlefield(P0, &[Card::BloodrockCyclops, Card::Island, Card::Island])
            .battlefield(P1, &[Card::Propaganda])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::BloodrockCyclops),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.tapped(Card::Island, 2),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
        // Under Mana Reflection one Island makes {U}{U}, which pays {2} for one attacker. The
        // engine offered Wild Nacatl, but the enumerating reference for combat counted the
        // Island as one mana and called the attack unpayable.
        Scenario::new("under Mana Reflection one Island pays for an attacker")
            .interaction(&[Card::ManaReflection, Card::WildNacatl])
            .battlefield(P0, &[Card::WildNacatl, Card::ManaReflection, Card::Island])
            .battlefield(P1, &[Card::Propaganda])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                // Done and Wild Nacatl.
                ME.deciding(DecisionKind::Attacker, 2),
                ME.attacks_with(Card::WildNacatl),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.tapped(Card::Island, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(19),
            ]),
    ];
}
