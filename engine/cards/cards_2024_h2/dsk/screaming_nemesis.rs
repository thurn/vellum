// Generated from the card store by `just card header`: notes go below the end marker.
//! Screaming Nemesis {2}{R}
//! Creature — Spirit, 3/3
//!
//! Haste
//! Whenever this creature is dealt damage, it deals that much damage to any other target. If a
//! player is dealt damage this way, they can't gain life for the rest of the game.
// End of the generated card header.

use crate::prelude::*;

use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ScreamingNemesis
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .target(&TargetSpec::any_target().other())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            },
            if_then(
                Condition::Did,
                &cant_gain_life(Players::Target(SpecIx::new(0)), Duration::Indefinite),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NEMESIS: &str = Card::ScreamingNemesis;

    /// P1 casts Lightning Bolt at Nemesis, so it is dealt lethal damage and its trigger still
    /// resolves, and then casts a sorcery that gains its controller 3 life.
    const fn bolted(name: &'static str, p1: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .interaction(&[Card::LightningBolt])
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[NEMESIS])
            .battlefield(P1, p1)
            .hand(P1, &[Card::LightningBolt, Prop::Sorcery])
    }

    pub const SCENARIOS: &[Scenario] = &[
        bolted(
            "Screaming Nemesis dealt damage hits the opponent and stops their life gain",
            &[Card::Mountain, Card::Plains, Prop::Vanilla],
        )
        .actions(&[
            THEM.casts(Card::LightningBolt),
            THEM.targets(NEMESIS),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Graveyard, NEMESIS, 1),
            THEM.life(17),
            THEM.casts(Prop::Sorcery),
            Resolve,
            THEM.life(17),
        ]),
        // Only the player it damaged can't gain life: its controller still can.
        Scenario::new("Screaming Nemesis leaves its controller's life gain alone")
            .interaction(&[Card::LightningBolt])
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[NEMESIS, Prop::Flier])
            .battlefield(P1, &[Card::Mountain, Card::Plains])
            .hand(P1, &[Card::LightningBolt, Prop::Sorcery])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets(NEMESIS),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                THEM.casts(Prop::Sorcery),
                Resolve,
                ME.life(23),
            ]),
        bolted(
            "Screaming Nemesis damaging a creature leaves life gain alone",
            &[Card::Mountain, Card::Plains, Prop::Vanilla, Prop::Vanilla],
        )
        .actions(&[
            THEM.casts(Card::LightningBolt),
            THEM.targets(NEMESIS),
            Resolve,
            ME.targets(Prop::Vanilla),
            Resolve,
            THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            THEM.casts(Prop::Sorcery),
            Resolve,
            THEM.life(23),
        ]),
        // Stormblood Berserker asks who was dealt damage, and Foggy Swamp Hunters's static
        // ability reads a tally, so noting the damage makes the layer results stale.
        Scenario::new("Screaming Nemesis in play while combat damage to a player is noted")
            .interaction(&[Card::StormbloodBerserker, Card::FoggySwampHunters])
            .battlefield(P0, &[NEMESIS, Card::FoggySwampHunters, Prop::Vanilla])
            .hand(P0, &[Card::StormbloodBerserker])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
        Scenario::new("Screaming Nemesis and Boros Reckoner blocked together put two damage triggers on the stack")
            .interaction(&[Card::BorosReckoner])
            .battlefield(P0, &[NEMESIS, Card::BorosReckoner])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(NEMESIS),
                ME.attacks_with(Card::BorosReckoner),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::BlockTarget, NEMESIS),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Card::BorosReckoner),
                ME.chooses(DecisionKind::TriggerOrder, NEMESIS),
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                THEM.life(16),
            ]),
    ];
}
