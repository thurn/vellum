// Generated from the card store by `just card header`: notes go below the end marker.
//! Platinum Emperion {8}
//! Artifact Creature — Golem, 8/8
//!
//! Your life total can't change. (You can't gain or lose life. You can't pay any amount of life
//! except 0.)
// End of the generated card header.

use crate::prelude::*;

/// Damage is still dealt to its controller and can have other results, such as the source's
/// controller gaining life from lifelink ([CR 120.3f]).
///
/// [CR 120.3f]: https://yawgatog.com/resources/magic-rules/#R1203f
pub static CARD: CardDef = Printed::PlatinumEmperion
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::LIFE_CANT_CHANGE),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EMPERION: &str = Card::PlatinumEmperion;
    const GRISELBRAND: &str = Card::Griselbrand;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // The ruling: "You can't pay a cost that includes the payment of any amount of life other
        // than 0 life." Griselbrand's "Pay 7 life" is not offered at 20 life, so the game gives no
        // priority and goes on to declare attackers.
        Scenario::new("Griselbrand's controller can't pay 7 life")
            .interaction(&[GRISELBRAND])
            .battlefield(P0, &[EMPERION, GRISELBRAND])
            .library(P0, &[Card::Island; 8])
            .actions(&[
                ME.deciding(DecisionKind::Attacker, 3),
                ME.life(20),
                ME.has_cards(Zone::Hand, 0),
            ]),
        // The ruling: "Platinum Emperion's ability doesn't prevent damage. Rather, it changes the
        // results of that damage. For example, if a creature with lifelink deals damage to you,
        // you won't lose any life, but its controller will still gain that much life."
        Scenario::new("lifelink damage to its controller still gains life")
            .interaction(&[GRISELBRAND])
            .battlefield(P0, &[GRISELBRAND])
            // Below 7 life: Griselbrand's ability is not offered, so no priority interrupts
            // combat.
            .life(P0, 6)
            .permanents(P1, &[Permanent::new(EMPERION).tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GRISELBRAND),
                ME.deciding(DecisionKind::Priority, 2),
                THEM.life(20),
                ME.life(13),
            ]),
        // The ruling: "Spells and abilities that would normally cause you to gain or lose life
        // still resolve, but the life-gain or life-loss part simply has no effect." Lightning
        // Bolt's 3 damage is dealt and P1 loses no life.
        Scenario::new("Lightning Bolt to its controller changes no life total")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[BOLT])
            .battlefield(P1, &[EMPERION])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
                ME.has(Zone::Graveyard, BOLT, 1),
            ]),
        // The same ruling for a spell's cost: Force of Will's alternative cost pays 1 life, so it
        // is not offered. With Lightning Bolt on the stack, P0 may pass or cast Counterspell from
        // its two Islands, and nothing else.
        Scenario::new("Force of Will's alternative cost is not offered")
            .interaction(&[BOLT, Card::ForceOfWill])
            .battlefield(P0, &[EMPERION, Card::Island, Card::Island])
            .hand(P0, &[Card::ForceOfWill, Card::Counterspell])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .at(1, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.deciding(DecisionKind::Priority, 2),
                ME.casts(Card::Counterspell),
                stack(0),
                ME.has(Zone::Hand, Card::ForceOfWill, 1),
                THEM.has(Zone::Graveyard, BOLT, 1),
            ]),
        Scenario::new("its controller gains no life from a spell")
            .interaction(&["Reviving Dose"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Platinum Emperion", "Plains", "Plains", "Plains"])
            .hand(P0, &["Reviving Dose"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "Reviving Dose"),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Reviving Dose"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
            ]),
        Scenario::new("its controller draws but loses no life")
            .interaction(&["Night's Whisper"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Platinum Emperion", "Swamp", "Swamp"])
            .hand(P0, &["Night's Whisper"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "Night's Whisper"),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Night's Whisper"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 2,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
            ]),
        Scenario::new("the creature is exiled and no life is gained")
            .interaction(&["Swords to Plowshares", "Silvercoat Lion"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Platinum Emperion", "Silvercoat Lion"])
            .library(P0, &[Card::Island; 10])
            .battlefield(P1, &["Plains"])
            .hand(P1, &["Swords to Plowshares"])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P1, "Swords to Plowshares"),
                Action::choose(P1, DecisionKind::Target, "Silvercoat Lion"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Swords to Plowshares"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Silvercoat Lion"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Silvercoat Lion"),
                    count: 0,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
            ]),
    ];
}
