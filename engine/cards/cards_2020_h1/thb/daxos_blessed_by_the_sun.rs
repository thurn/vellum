// Generated from the card store by `just card header`: notes go below the end marker.
//! Daxos, Blessed by the Sun {W}{W}
//! Legendary Enchantment Creature — Demigod, 2/*
//!
//! Daxos's toughness is equal to your devotion to white. (Each {W} in the mana costs of permanents
//! you control counts toward your devotion to white.)
//! Whenever another creature you control enters or dies, you gain 1 life.
// End of the generated card header.

use crate::prelude::*;

static GAIN_ONE: Effect = gain_life(you(), 1);

pub static CARD: CardDef = Printed::DaxosBlessedByTheSun
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[toughness_is(&Amount::Devotion {
                players: Players::You,
                colors: Colors::WHITE,
            })],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::Another(creature_you_control()),
        ))
        .effect(&GAIN_ONE),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::Another(creature_you_control()),
        ))
        .effect(&GAIN_ONE)
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DAXOS: &str = Card::DaxosBlessedByTheSun;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Daxos defines its toughness in hand and alone, and does not trigger for itself",
        )
        .battlefield(P0, &[Card::Plains, Card::Plains])
        .hand(P0, &[DAXOS])
        .actions(&[
            ME.pt_in(Zone::Hand, DAXOS, 2, 0),
            ME.casts(DAXOS),
            Resolve,
            ME.pt(DAXOS, 2, 2),
            ME.life(20),
        ]),
        Scenario::new("Hybrid and Phyrexian white symbols count toward Daxos's devotion")
            .interaction(&[Card::LurrusOfTheDreamDen, Card::PorcelainLegionnaire])
            .battlefield(
                P0,
                &[DAXOS, Card::LurrusOfTheDreamDen, Card::PorcelainLegionnaire],
            )
            .actions(&[ME.pt(DAXOS, 2, 5)]),
        Scenario::new("Marked damage becomes lethal when Daxos's devotion drops")
            .interaction(&[Card::Naturalize])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[DAXOS, Prop::Artifact, Card::Forest, Card::Forest])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::Naturalize])
            .actions(&[
                ME.pt(DAXOS, 2, 3),
                ME.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                ME.passes(),
                ME.chooses(DecisionKind::Blocker, DAXOS),
                advance_to(2, TurnStep::EndOfCombat),
                ME.controls(DAXOS, 1),
                THEM.passes(),
                ME.casts(Card::Naturalize),
                ME.targets(Prop::Artifact),
                ME.has(Zone::Graveyard, DAXOS, 1),
            ]),
        Scenario::new("Daxos gains life when another creature enters or dies, including tokens")
            .interaction(&[Card::LightningBolt, Card::LegionWarboss])
            .battlefield(
                P0,
                &[
                    DAXOS,
                    Card::LegionWarboss,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Prop::Vanilla, Card::LightningBolt])
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.life(21),
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.life(22),
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                Resolve,
                ME.life(23),
            ]),
        Scenario::new("Daxos does not trigger when another creature is exiled")
            .interaction(&[Card::SwordsToPlowshares])
            .battlefield(P0, &[DAXOS, Prop::Vanilla, Card::Plains])
            .hand(P0, &[Card::SwordsToPlowshares])
            .actions(&[
                ME.casts(Card::SwordsToPlowshares),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                stack(0),
                ME.life(22),
            ]),
    ];
}
