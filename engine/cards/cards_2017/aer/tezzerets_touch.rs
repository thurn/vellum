// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret's Touch {1}{U}{B}
//! Enchantment — Aura
//!
//! Enchant artifact
//! Enchanted artifact is a creature with base power and toughness 5/5 in addition to its other
//! types.
//! When enchanted artifact is put into a graveyard, return that card to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretsTouch
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&return_to_hand(that_card())),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[
            (1, Reference::That(ReferenceNoun::Card)),
            (2, Reference::It),
        ]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tezzeret's Touch returns a destroyed artifact to its owner")
                .interaction(&[Card::Naturalize])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Swamp,
                        Card::Island,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[Card::TezzeretsTouch, Card::Naturalize])
                .battlefield(P1, &[Prop::Artifact])
                .actions(&[
                    ME.casts(Card::TezzeretsTouch),
                    Resolve,
                    ME.casts(Card::Naturalize),
                    ME.targets(Prop::Artifact),
                    Resolve,
                    Resolve,
                    THEM.has(Zone::Hand, Prop::Artifact, 1),
                ]),
        ];
}
