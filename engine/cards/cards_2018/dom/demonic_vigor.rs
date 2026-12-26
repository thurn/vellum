// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Vigor {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! When enchanted creature dies, return that card to its owner's hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicVigor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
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
    .wordings(&[Wording::of(2).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VIGOR: &str = Card::DemonicVigor;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Demonic Vigor returns the card its dead creature became")
                .interaction(&[Card::GetLost])
                .hand(P0, &[VIGOR, Card::GetLost])
                .battlefield(
                    P0,
                    &[Prop::Vanilla, Card::Plains, Card::Plains, Card::Swamp],
                )
                .actions(&[
                    ME.casts(VIGOR),
                    Resolve,
                    ME.casts(Card::GetLost),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    Resolve,
                    ME.controls(Prop::Vanilla, 0),
                    ME.has(Zone::Hand, Prop::Vanilla, 1),
                    ME.has(Zone::Graveyard, VIGOR, 1),
                ]),
        ];
}
