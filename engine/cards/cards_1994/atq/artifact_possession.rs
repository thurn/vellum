// Generated from the card store by `just card header`: notes go below the end marker.
//! Artifact Possession {2}{B}
//! Enchantment — Aura
//!
//! Enchant artifact
//! Whenever enchanted artifact becomes tapped or a player activates an ability of enchanted
//! artifact without {T} in its activation cost, this Aura deals 2 damage to that artifact's
//! controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ACTIVATES: Trigger = Trigger::of(
    TriggerEvent::Acts(Acts::of(vellum_card::Act::ActivatesWithoutTap)),
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::ArtifactPossession
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::triggered(
            &const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo).also(&ACTIVATES) },
        )
        .effect(&deal_damage_to(
            Players::ControllerOf(Objects::TriggeredOn),
            2,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(4, Reference::That(ReferenceNoun::Artifact))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const POSSESSION: &str = Card::ArtifactPossession;
    const ENGINE: &str = Card::DragonEngine;
    const RAVAGER: &str = Card::ArcboundRavager;
    const STONE: &str = Card::MindStone;

    /// P0 casts Artifact Possession on an artifact P1 controls.
    const ENCHANTS: Scenario = Scenario::setup()
        .hand(P0, &[POSSESSION])
        .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp]);

    pub const SCENARIOS: &[Scenario] = &[
        ENCHANTS
            .titled("An ability without {T} deals 2 damage to the artifact's controller")
            .interaction(&[ENGINE])
            .battlefield(P1, &[ENGINE, Card::Mountain, Card::Mountain])
            .actions(&[
                ME.casts(POSSESSION),
                Resolve,
                ME.passes(),
                THEM.activates(ENGINE, 0),
                Resolve,
                THEM.life(18),
                ME.life(20),
            ]),
        ENCHANTS
            .titled("A mana ability with {T} triggers once, from the tap")
            .interaction(&[STONE])
            .battlefield(P1, &[STONE])
            .actions(&[
                ME.casts(POSSESSION),
                Resolve,
                ME.passes(),
                THEM.activates(STONE, 0),
                stack(1),
                Resolve,
                THEM.life(18),
            ]),
        ENCHANTS
            .titled("An artifact sacrificed for its own ability still costs its controller 2")
            .interaction(&[RAVAGER])
            .permanents(
                P1,
                &[Permanent::new(RAVAGER).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.casts(POSSESSION),
                Resolve,
                ME.passes(),
                THEM.activates(RAVAGER, 0),
                Resolve,
                THEM.has(Zone::Graveyard, RAVAGER, 1),
                THEM.life(18),
            ]),
    ];
}
