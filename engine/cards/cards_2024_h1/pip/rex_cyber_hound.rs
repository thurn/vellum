// Generated from the card store by `just card header`: notes go below the end marker.
//! Rex, Cyber-Hound {1}{W}{U}
//! Legendary Artifact Creature — Robot Dog, 2/2
//!
//! Whenever Rex deals combat damage to a player, they mill two cards and you get {E}{E} (two energy
//! counters).
//! Pay {E}{E}: Choose target creature card in a graveyard. Exile it with a brain counter on it.
//! Activate only as a sorcery.
//! Rex has all activated abilities of all cards in exile with brain counters on them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LENT: Lent = Lent {
    from: LentFrom::Exile(with_counter(CounterKind::Brain)),
    which: Lends::Activated,
};

static LEND_ABILITIES: LayerSpec = LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[Modification::Lend(&LENT)],
};

pub static CARD: CardDef = Printed::RexCyberHound
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            mill(that_player(), 2),
            Effect::AddPlayerCounters {
                player: you(),
                kind: CounterKind::Energy,
                count: Amount::Fixed(2),
            },
        ])),
        Ability::activated(Cost::part(&CostPart::PayCounters(CounterKind::Energy, 2)))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                exile(target()),
                add_counters(those(), CounterKind::Brain, 1),
            ])),
        Ability::static_ability(&LEND_ABILITIES),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REX: &str = Card::RexCyberHound;

    const fn energy(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Energy,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Combat damage trigger: damaged opponent mills two and controller gets two energy.
        Scenario::new("Rex combat damage mills the opponent two and gives two energy")
            .battlefield(P0, &[REX])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(REX),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                THEM.has(Zone::Graveyard, Card::Island, 2),
                ME.player_counters(CounterKind::Energy, 2),
            ]),
        // Exiling a creature card with a brain counter grants Rex its activated ability.
        Scenario::new("Rex gains activated abilities of creature cards exiled with brain counters")
            .interaction(&[Card::LlanowarElves])
            .battlefield(P0, &[REX])
            .player_counters(P0, &[energy(2)])
            .graveyard(P0, &[Card::LlanowarElves])
            .hand(P0, &[Card::LlanowarElves])
            .actions(&[
                ME.activates(REX, 1),
                Resolve,
                ME.player_counters(CounterKind::Energy, 0),
                ME.has(Zone::Exile, Card::LlanowarElves, 1),
                ME.casts(Card::LlanowarElves),
                ME.tapped(REX, 1),
                Resolve,
                ME.controls(Card::LlanowarElves, 1),
            ]),
        // A second Rex sees brain-countered cards exiled by an earlier Rex.
        Scenario::new("A new Rex sees brain-countered cards in exile from an earlier Rex")
            .interaction(&[Card::LlanowarElves, Card::LightningBolt])
            .battlefield(P0, &[REX, Card::Plains, Card::Island, Card::Mountain])
            .battlefield(P1, &[Card::Mountain])
            .player_counters(P0, &[energy(2)])
            .graveyard(P0, &[Card::LlanowarElves])
            .hand(P0, &[REX, Card::LlanowarElves])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.activates(REX, 1),
                Resolve,
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(REX),
                ME.controls(REX, 0),
                ME.casts(REX),
                Resolve,
                ME.controls(REX, 1),
                // Summoning-sick Rex cannot tap yet; advance to next turn to use the lent tap.
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Card::LlanowarElves),
                ME.tapped(REX, 1),
                Resolve,
                ME.controls(Card::LlanowarElves, 1),
            ]),
    ];
}
