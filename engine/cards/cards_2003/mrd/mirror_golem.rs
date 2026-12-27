// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Golem {6}
//! Artifact Creature — Golem, 3/4
//!
//! Imprint — When this creature enters, you may exile target card from a graveyard.
//! This creature has protection from each of the exiled card's card types. (Artifact, battle,
//! creature, enchantment, instant, kindred, land, planeswalker, and sorcery are card types.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorGolem
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&may(you(), &exile_linked(target()))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::CardTypesOf(
                &Objects::ExiledWithThis,
            ))],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GOLEM: &str = Card::MirrorGolem;

    /// Player 0 casts Mirror Golem, and player 1 has a red instant to aim at it.
    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Island; 6])
        .hand(P0, &[GOLEM])
        .battlefield(P1, &[Card::Mountain, Prop::Vanilla])
        .hand(P1, &[Card::LightningBolt]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("an exiled instant card gives protection from instants")
            .interaction(&[Card::LightningBolt])
            .graveyard(P1, &[Card::LightningBolt])
            .actions(&[
                ME.casts(GOLEM),
                Resolve,
                Resolve,
                ME.yes(),
                THEM.has(Zone::Exile, Card::LightningBolt, 1),
                THEM.casts(Card::LightningBolt),
                // Two players and the other creature.
                THEM.deciding(DecisionKind::Target, 3),
            ]),
        BASE.titled("an exiled artifact creature card gives protection from both card types")
            .interaction(&[Card::Bonesplitter, Card::ArcboundWorker])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Bonesplitter,
                    Prop::GreenCreature,
                    Prop::Vanilla,
                ],
            )
            .graveyard(P1, &[Card::ArcboundWorker])
            .hand(P1, &[])
            .actions(&[
                ME.casts(GOLEM),
                Resolve,
                Resolve,
                ME.yes(),
                ME.activates(Card::Bonesplitter, 1),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GOLEM),
                ME.done_attacking(),
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        BASE.titled("a declined exile gives protection from nothing")
            .interaction(&[Card::LightningBolt])
            .graveyard(P1, &[Card::LightningBolt])
            .actions(&[
                ME.casts(GOLEM),
                Resolve,
                Resolve,
                ME.no(),
                THEM.casts(Card::LightningBolt),
                // Two players and both creatures.
                THEM.deciding(DecisionKind::Target, 4),
            ]),
    ];
}
