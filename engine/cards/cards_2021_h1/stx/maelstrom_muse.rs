// Generated from the card store by `just card header`: notes go below the end marker.
//! Maelstrom Muse {1}{U}{U/R}{R}
//! Creature — Djinn Wizard, 2/4
//!
//! Flying
//! Whenever this creature attacks, the next instant or sorcery spell you cast this turn costs {X}
//! less to cast, where X is this creature's power as this ability resolves.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaelstromMuse
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&change_rule(
        &RuleChange::spell_costs(
            Players::You,
            instant_or_sorcery(),
            SpellCost::NextLessBy(&Amount::Power(this())),
        ),
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MUSE: &str = Card::MaelstromMuse;
    const DIVINATION: &str = Card::Divination;

    pub const SCENARIOS: &[Scenario] = &[
        // The Muse's power is 2, so the first Divination costs only {U} and the second {2}{U}. The
        // creature spell cast before them is no instant or sorcery, and leaves the effect.
        Scenario::new("Maelstrom Muse lowers only the next instant or sorcery's cost")
            .interaction(&[DIVINATION])
            .battlefield(P0, &[MUSE, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Prop::ColorlessCreature, DIVINATION, DIVINATION])
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.passes(),
                ME.attacks_with(MUSE),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                ME.casts(DIVINATION),
                ME.tapped(Card::Island, 1),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 2),
                // Two Islands are left: pass or play a Swamp, and no second Divination.
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        Scenario::new("two Maelstrom Muses lower the cost of the same spell")
            .interaction(&[Card::Tidings])
            .battlefield(P0, &[MUSE, MUSE, Card::Island, Card::Island])
            .hand(P0, &[Card::Tidings])
            .library(P0, &[Card::Swamp; 5])
            .actions(&[
                ME.attacks_with(MUSE),
                ME.attacks_with(MUSE),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(Card::Tidings),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 4),
            ]),
        // The power is read as the ability resolves, of the Muse as it last was.
        Scenario::new("Maelstrom Muse returned in response still lowers the cost")
            .interaction(&[DIVINATION, Card::Unsummon])
            .battlefield(P0, &[MUSE, Card::Island, Card::Island])
            .hand(P0, &[DIVINATION, Card::Unsummon])
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MUSE),
                // The Muse is the only creature to target, and the ability is still on the stack.
                ME.casts(Card::Unsummon),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Hand, MUSE, 1),
                ME.casts(DIVINATION),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 2),
            ]),
    ];
}
