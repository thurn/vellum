// Generated from the card store by `just card header`: notes go below the end marker.
//! Resurrection Orb {2}
//! Artifact — Equipment
//!
//! Equipped creature has lifelink.
//! Whenever equipped creature dies, return that card to the battlefield under its owner's control
//! at the beginning of the next end step.
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread cb8405fff442, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResurrectionOrb
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&delay_with(3, Objects::TriggeredOn)),
        Ability::equip(mana("{4}")),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The equipped creature that dies returns at the next end step")
                .battlefield(
                    P0,
                    &[
                        Card::ResurrectionOrb,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Prop::GreenCreature,
                    ],
                )
                .interaction(&[Card::LightningBolt])
                .hand(P1, &[Card::LightningBolt])
                .battlefield(P1, &[Card::Mountain])
                .actions(&[
                    ME.activates(Card::ResurrectionOrb, 0),
                    ME.chooses(DecisionKind::Target, Prop::GreenCreature),
                    Resolve,
                    ME.passes(),
                    THEM.casts(Card::LightningBolt),
                    THEM.chooses(DecisionKind::Target, Prop::GreenCreature),
                    Resolve,
                    ME.controls(Prop::GreenCreature, 0),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.controls(Prop::GreenCreature, 1),
                ]),
        ];
}
